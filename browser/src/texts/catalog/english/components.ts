/**
 * The English texts the base components of 0.3.0 draw themselves (DSG-10.3), in the subset of
 * ICU MessageFormat of ENG-3.17.
 */
/** The English texts of the base components of 0.3.0. */
export const ENGLISH_COMPONENTS = {
  "component.text_field.limit": "{count} of {limit} characters",
  "component.load_more": "Load {count} more",
  "component.load_more.done": "{count, plural, one {# more loaded} other {# more loaded}}",
  "component.breadcrumb": "Folder path",
  "component.file.choose": "Choose a file",
  "component.file.drop": "or drop it here",
  "component.file.accepts": "{kinds}, up to {size}",
  "component.file.remove": "Remove {name}",
  "component.file.wrong_kind": "This kind of file cannot be used. Use {kinds}, up to {size}.",
  "component.file.too_large": "This file is larger than {size}.",
} as const;
