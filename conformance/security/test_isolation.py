"""The check `isolation` (TST-2.5 kind 4, ENG-5.9): for every pair of people of the suite,
neither receives an item, a list entry, a search match, a count or an event of the other beyond
their grants. Views and exports, whose routes come in later versions, answer nothing yet.

Each person asks every route of 0.3.0 that lists, reads or finds, with the `id` of every item of
the world, and listens to their events while the others act; then everything they received is
searched for the items they may not receive."""
import json
import unittest

from conformance.security.isolation import EventStream, Item, beyond_grants
from conformance.security.library import SIDES, LibraryCase, request_document

LISTS = (
    "/folders", "/folders?trash=true", "/folders?limit=1", "/entries", "/entries?order=changed",
    "/entries?trash=true", "/entries?limit=1", "/entries?kind=dashboard", "/activity", "/activity?limit=1",
    "/me", "/me/sessions", "/capabilities",
)
LATER = ("/entries/{id}/versions", "/entries/{id}/draft", "/entries/{id}/views", "/exports/{id}")
KINDS = ("reader", "author", "lead")
MOST_PAGES = 100


class SearchTests(unittest.TestCase):
    """The search of what a person received finds an item beyond their grants; without these
    cases, a search that finds nothing would prove nothing."""

    ITEM = Item("e_0a", "Hidden plan", frozenset({"author-north"}))

    def test_con_17_6_an_item_received_beyond_the_grants_is_found_by_its_id_and_by_its_name(self):
        for text in ('{"id":"e_0a"}', "data: about Hidden plan"):
            with self.subTest(text=text):
                found = beyond_grants("reader-south", {"GET /entries": text}, [self.ITEM])
                self.assertEqual(found, [("Hidden plan", "GET /entries")])

    def test_con_17_6_an_item_of_their_own_is_not_beyond_the_grants(self):
        self.assertEqual(beyond_grants("author-north", {"GET /entries": "e_0a"}, [self.ITEM]), [])

    def test_con_17_6_nothing_is_found_when_nothing_was_received(self):
        self.assertEqual(beyond_grants("reader-south", {"GET /entries": '{"items":[]}'}, [self.ITEM]), [])


class Isolation(LibraryCase):
    """The two sides, their personal folders and the administrator."""

    @classmethod
    def make_world(cls):
        cls.items = []
        cls.folder_ids = []
        cls.entry_ids = []
        cls.everyone = [cls.administrator()]
        for side in SIDES:
            cls.everyone += [getattr(cls, kind)(side) for kind in KINDS]
        for side in SIDES:
            cls.make_side(side)

    @classmethod
    def keep(cls, document, *seen_by):
        """Keeps the item `document`, which only `seen_by` may receive."""
        ids = cls.entry_ids if document["contract"] == "ceyx.entry" else cls.folder_ids
        ids.append(document["id"])
        cls.items.append(Item(document["id"], document["name"], frozenset(seen_by)))
        return document

    @classmethod
    def make_side(cls, side):
        """The items of `side`: a folder, a folder in it and an entry of each, an entry and a
        folder in the trash bin, and an entry in the personal folder of the author."""
        author, lead = cls.author(side), cls.lead(side)
        readers = [f"{kind}-{side}" for kind in KINDS] + ["administrator"]
        recoverers = [f"lead-{side}", "administrator"]
        shared = cls.keep(cls.side_folder(side, f"Shared {side}"), *readers)
        inside = cls.keep(cls.new_folder(lead, f"Inside {side}", shared["id"]), *readers)
        cls.keep(cls.document(author.import_dashboard(f"Plan {side}", shared["id"]), 201), *readers)
        cls.keep(cls.document(author.import_dashboard(f"Detail {side}", inside["id"]), 201), *readers)
        waste = cls.document(lead.import_dashboard(f"Waste {side}", shared["id"]), 201)
        cls.keep(cls.document(lead.act(waste, "delete")), *recoverers)
        box = cls.new_folder(lead, f"Box {side}", shared["id"])
        cls.keep(cls.document(lead.act(box, "delete_folder")), *recoverers)
        cls.keep(cls.document(author.import_dashboard(f"Note {side}"), 201), author.name)

    def pages(self, person, path):
        """The bodies of every page of the list `path`, by place."""
        found = {}
        target = path
        for number in range(1, MOST_PAGES):
            answer = person.get(target)
            found[f"GET {path}, page {number}"] = answer.text()
            after = json.loads(answer.body).get("after") if answer.status == 200 else None
            if after is None:
                return found
            target = f"{path}{'&' if '?' in path else '?'}after={after}"
        raise AssertionError(f"{path} did not end in {MOST_PAGES} pages")

    def received(self, person):
        """Everything `person` receives when they ask every route with every `id`, by place. The
        place of an answer about one item says which: an `id` a person sent is no news to them,
        and no answer repeats it."""
        found = {}
        for path in LISTS:
            found.update(self.pages(person, path))
        for folder in self.folder_ids:
            for path in (f"/folders/{folder}", f"/entries?folder={folder}", f"/folders?parent={folder}"):
                found[f"GET {path}"] = person.get(path).text()
            body = request_document("rename_folder", on=f"sha256:{'4' * 64}", name="Invented")
            found[f"rename_folder {folder}"] = person.post(f"/folders/{folder}/acts", body).text()
        for entry in self.entry_ids:
            for path in (f"/entries/{entry}", *(later.format(id=entry) for later in LATER)):
                found[f"GET {path}"] = person.get(path).text()
            body = request_document("rename", on=f"sha256:{'4' * 64}", name="Invented")
            found[f"rename {entry}"] = person.post(f"/entries/{entry}/acts", body).text()
        for item in self.items:
            found[f"POST /search {item.name}"] = person.search(item.name).text()
        return found

    def test_con_17_6_con_16_15_nobody_receives_an_item_beyond_their_grants(self):
        for person in self.everyone:
            with self.subTest(person=person.name):
                received = self.received(person)
                if person.name == "administrator":
                    # The administrator reads every record of the log, with its names (ROL-2.5).
                    received = {place: text for place, text in received.items() if "/activity" not in place}
                self.assertEqual(beyond_grants(person.name, received, self.items), [])

    def test_con_64_5_con_65_1_nobody_counts_an_item_beyond_their_grants(self):
        for person in self.everyone:
            seen = [item for item in self.items if person.name in item.seen_by]
            with self.subTest(person=person.name):
                entries = self.document(person.get("/entries"))["items"]
                trashed = self.document(person.get("/entries?trash=true"))["items"]
                expected = {item.id for item in seen} & set(self.entry_ids)
                self.assertEqual({entry["id"] for entry in entries + trashed}, expected)
                for item in self.items:
                    found = self.document(person.search(item.name))["items"]
                    in_trash = item.name.startswith("Waste")
                    is_entry = item.id in self.entry_ids
                    count = int(item in seen and is_entry and not in_trash)
                    self.assertEqual([entry["id"] for entry in found], [item.id] * count, item.name)


class IsolationOfEvents(LibraryCase):
    """Everybody listens while each side acts."""

    @classmethod
    def make_world(cls):
        cls.everyone = [cls.administrator()]
        for side in SIDES:
            cls.everyone += [getattr(cls, kind)(side) for kind in KINDS]
        cls.shared = {side: cls.side_folder(side, f"Shared {side}") for side in SIDES}

    def acts_of(self, side, turn):
        """The acts of `side`: a folder, an entry in it, and an entry of the author's own. It
        answers their items, that of the folder last, and leaves the event of the folder last."""
        people = frozenset([*(f"{kind}-{side}" for kind in KINDS), "administrator"])
        author, lead = self.author(side), self.lead(side)
        own = self.document(author.import_dashboard(f"Own {turn} {side}"), 201)
        folder = self.new_folder(lead, f"Folder {turn} {side}", self.shared[side]["id"])
        entry = self.document(lead.import_dashboard(f"Entry {turn} {side}", folder["id"]), 201)
        return [
            Item(own["id"], own["name"], frozenset({author.name})),
            Item(own["folder"], f"Invented author-{side}", frozenset({author.name})),
            Item(entry["id"], entry["name"], people),
            Item(folder["id"], folder["name"], people),
        ]

    def test_con_14_13_nobody_receives_an_event_of_an_item_beyond_their_grants(self):
        """Each side acts in turn, first one and then the other. The events of a server come in
        the order of the acts, so when the people of the side that acted last have its event,
        any event of the acts of the other side would have come before."""
        streams = {person.name: EventStream(person) for person in self.everyone}
        items = []
        try:
            for turn, order in enumerate((SIDES, SIDES[::-1])):
                for side in order:
                    items += self.acts_of(side, turn)
                heard = [streams[f"{kind}-{order[-1]}"] for kind in KINDS]
                last = items[-1].id
                self.wait_for(lambda: all(last in stream.text() for stream in heard), "the events of the acts")
        finally:
            for stream in streams.values():
                stream.close()
        items += [Item(shared["id"], shared["name"], frozenset([*(f"{kind}-{side}" for kind in KINDS),
                                                                "administrator"]))
                  for side, shared in self.shared.items()]
        for name, stream in streams.items():
            with self.subTest(person=name):
                self.assertEqual(beyond_grants(name, {"GET /events": stream.text()}, items), [])
