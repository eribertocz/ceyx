"""The comparison of a schema with the one of the last release (CON-1.15).

`narrowings(old, new)` lists every place where `new` may reject a document `old` accepted. The
comparison proves compatibility, it does not guess it: a change it cannot prove harmless is a
narrowing. What it proves harmless: an annotation changed; a value added to `enum`; an upper
limit raised or a lower one lowered; a required field made optional; a field added where the old
schema refused unknown fields; a definition added; a keyword that constrains removed; a
condition of `allOf` removed, or added when its `if` requires a field with values the old schema
refused there. Everything else, from a dropped value to a changed `pattern` or
`$ref`, is a narrowing.
"""

ANNOTATIONS = frozenset({"$schema", "$id", "title", "description", "$comment", "deprecated", "examples"})
UPPER_LIMITS = ("maxLength", "maxItems", "maximum", "maxProperties")
LOWER_LIMITS = ("minLength", "minItems", "minimum", "minProperties")
CONDITION = ("if", "then", "else")
COMPARED = frozenset(
    {"$defs", "type", "const", "enum", "required", "properties", "additionalProperties"}
    | {"items", "oneOf", "allOf", "x-ceyx-code"}
    | set(UPPER_LIMITS)
    | set(LOWER_LIMITS)
    | set(CONDITION)
)
"""`x-ceyx-code` names the code of a refusal; it changes no document's validity (CON-1.26)."""


def _token(name):
    return str(name).replace("~", "~0").replace("/", "~1")


def _place(pointer):
    return pointer or "/"


def _limit_narrowings(old, new, pointer):
    found = []
    for keyword in UPPER_LIMITS + LOWER_LIMITS:
        before, after = old.get(keyword), new.get(keyword)
        if after is None or before == after:
            continue
        upper = keyword in UPPER_LIMITS
        if before is None:
            found.append(f"{_place(pointer)}: {keyword} {after} is added")
        elif after < before if upper else after > before:
            found.append(f"{_place(pointer)}: {keyword} {before} becomes {after}")
    return found


def _type_narrowings(old, new, pointer):
    after = new.get("type")
    if after is None:
        return []
    before = old.get("type")
    before_types = before if isinstance(before, list) else [before]
    after_types = after if isinstance(after, list) else [after]
    if before is None or not set(before_types) <= set(after_types):
        return [f"{_place(pointer)}: type {before} becomes {after}"]
    return []


def _accepted_values(schema):
    """The closed list of values `schema` accepts, or None when it has no `const` or `enum`."""
    if "const" in schema:
        return [schema["const"]]
    return schema.get("enum")


def _typed(values):
    return {(type(value).__name__, repr(value)) for value in values}


def _value_narrowings(old, new, pointer):
    after = _accepted_values(new)
    if after is None:
        return []
    before = _accepted_values(old)
    if before is None:
        return [f"{_place(pointer)}: only the values {after!r} are accepted now"]
    allowed = _typed(after)
    return [
        f"{_place(pointer)}: the value {value!r} is no longer accepted"
        for value in before
        if (type(value).__name__, repr(value)) not in allowed
    ]


def _required_narrowings(old, new, pointer):
    before = set(old.get("required", []))
    return [
        f"{_place(pointer)}: the field {name!r} is now required"
        for name in new.get("required", [])
        if name not in before
    ]


def _open_schema(additional):
    """The schema of `additionalProperties`: absent or `true` accepts anything."""
    if additional is None or additional is True:
        return {}
    return additional


def _property_narrowings(old, new, pointer):
    found = []
    before, after = old.get("properties", {}), new.get("properties", {})
    old_rest, new_rest = old.get("additionalProperties"), new.get("additionalProperties")
    for name, schema in before.items():
        place = f"{pointer}/properties/{_token(name)}"
        if name in after:
            found += narrowings(schema, after[name], place)
        elif new_rest is False:
            found.append(f"{place}: the field {name!r} is removed")
        else:
            found += narrowings(schema, _open_schema(new_rest), place)
    if old_rest is not False:
        for name in sorted(set(after) - set(before)):
            place = f"{pointer}/properties/{_token(name)}"
            found += narrowings(_open_schema(old_rest), after[name], place)
    if old_rest is not False:
        if new_rest is False:
            found.append(f"{pointer}/additionalProperties: fields not listed are refused now")
        else:
            found += narrowings(_open_schema(old_rest), _open_schema(new_rest), f"{pointer}/additionalProperties")
    return found


def _definition_narrowings(old, new, pointer):
    found = []
    after = new.get("$defs", {})
    for name, schema in old.get("$defs", {}).items():
        place = f"{pointer}/$defs/{_token(name)}"
        if name in after:
            found += narrowings(schema, after[name], place)
        else:
            found.append(f"{place}: the definition {name!r} is removed")
    return found


def _item_narrowings(old, new, pointer):
    if "items" not in new:
        return []
    return narrowings(old.get("items", {}), new["items"], f"{pointer}/items")


def _alternative_narrowings(old, new, pointer):
    if "oneOf" not in new:
        return []
    if "oneOf" not in old:
        return [f"{pointer}/oneOf: alternatives are added"]
    found = []
    for index, alternative in enumerate(old["oneOf"]):
        place = f"{pointer}/oneOf/{index}"
        same = [item for item in new["oneOf"] if item == alternative]
        typed = [item for item in new["oneOf"] if "type" in item and item.get("type") == alternative.get("type")]
        if same:
            continue
        if typed:
            found += narrowings(alternative, typed[0], place)
        else:
            found.append(f"{place}: the alternative is removed or changed")
    return found


def _applies_only_to_refused_values(old, condition):
    """True when the `if` of `condition` holds only for values `old` refused: it requires a field
    whose values it lists, and `old` accepted none of them there."""
    test = condition.get("if") if isinstance(condition, dict) else None
    if not isinstance(test, dict):
        return False
    old_fields = old.get("properties", {})
    for name in test.get("required", []):
        values = _accepted_values(test.get("properties", {}).get(name, {}))
        if values is None:
            continue
        if name not in old_fields and old.get("additionalProperties") is False:
            return True
        before = _accepted_values(old_fields.get(name, {}))
        if before is not None and not _typed(values) & _typed(before):
            return True
    return False


def _condition_narrowings(old, new, pointer):
    found = []
    before = old.get("allOf", [])
    for index, condition in enumerate(new.get("allOf", [])):
        if condition not in before and not _applies_only_to_refused_values(old, condition):
            found.append(f"{pointer}/allOf/{index}: the condition is added or changed")
    old_condition = tuple(old.get(keyword) for keyword in CONDITION)
    new_condition = tuple(new.get(keyword) for keyword in CONDITION)
    if any(part is not None for part in new_condition) and new_condition != old_condition:
        found.append(f"{_place(pointer)}: the condition if, then, else is added or changed")
    return found


def _other_narrowings(old, new, pointer):
    """Any other keyword: removed is harmless, added or changed is not proven compatible."""
    return [
        f"{_place(pointer)}: {keyword} is added or changed"
        for keyword in sorted(set(new) - ANNOTATIONS - COMPARED)
        if old.get(keyword) != new[keyword]
    ]


def narrowings(old, new, pointer=""):
    """Returns every place where the schema `new` may reject a value the schema `old` accepted,
    one line each, `pointer` being the place of both inside their file."""
    if old == new:
        return []
    if not isinstance(old, dict) or not isinstance(new, dict):
        return [f"{_place(pointer)}: the schema is replaced"]
    found = []
    for compare in (
        _type_narrowings,
        _value_narrowings,
        _limit_narrowings,
        _required_narrowings,
        _property_narrowings,
        _definition_narrowings,
        _item_narrowings,
        _alternative_narrowings,
        _condition_narrowings,
        _other_narrowings,
    ):
        found += compare(old, new, pointer)
    return found
