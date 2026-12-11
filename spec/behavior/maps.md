# 16. Maps

The map panel: what it shows, where the base map and the boundaries come from, the queries and
the limits. Quality of drawing and motion is 10.6. It builds on the row "Maps" of scope 4.1,
PRI-1, PRI-2 and 6.3 (no third-party service).

## MAP-1 Principles

- **MAP-1.1.** Nothing leaves. The base map, the boundaries, the label glyphs and the icons of
  a map are served by Ceyx from its own storage. A map never asks another site for anything,
  and no place name or coordinate is sent anywhere to be located.
- **MAP-1.2.** A map draws what a query answered (CHT-1.2). Ceyx does not group points into
  clusters with a count, because that count would be a figure nobody asked the model for.
- **MAP-1.3.** Nothing is dropped in silence: a value that has no place on the map is
  counted and listed (MAP-4.4).
- **MAP-1.4.** Moving and zooming the map never changes data. Selecting the area in view
  is an explicit act (MAP-7.3).
- **MAP-1.5.** Every map has a table view with the same figures; a screen reader gets the
  name and description of VIS-14.3 and reaches the table as the next control (CHT-1.5).

## MAP-2 The map panel and its layers

- **MAP-2.1.** One map panel holds one to three layers over the same base map, each with its
  own legend entry, shown or hidden by the reader (kept in the view state, CON-8).
- **MAP-2.2.** Grouping points by a grid or by distance comes from the model (a field of the
  cell), never from the browser (MAP-1.2). Until the model gives it, many points are shown
  as points or as density from points (MAP-5.5).
- **MAP-2.3.** A map is one panel of type `map` (CHT-1.1). Its field `layers` (CON-3) is a
  list; each layer has a `type` of this table, its own places, and its own filters and fields
  (CON-3.17). Places are written as in CHT-2.5.

  | Layer type | Shows | Places |
  |---|---|---|
  | `map_regions` | Regions colored by a value | `value` (1; M); `region` (1; F, matched by the layer's `boundary_set` and `property`, MAP-4.2); `levels` (0–3; F, each matched by its entry of `level_sets`, for drill) |
  | `map_points` | A point or a bubble per place | `latitude` (1; F); `longitude` (1; F); `size` (0–1; M); `color_by` (0–1; M or F); `detail` (0–3; M or F) |
  | `map_density` | Where points concentrate, as intensity of color (MAP-5.5) | `latitude` (1; F) and `longitude` (1; F), or `cell` (1; F of a grid of the model); `weight` (0–1; M) |
  | `map_flows` | Arcs between an origin and a destination, width by value | `value` (1; M); each end either `from_latitude` and `from_longitude` (1 F each), or `from_region` (1 F); the same with `to_` (CON-3.17) |

- **MAP-2.4.** Options of a `map` panel, all in the definition: `projection` (MAP-3.5) and the
  starting center and zoom (`start`, CON-38.8); per layer the classes (MAP-5.2). The source of a
  density (MAP-5.5) follows from its places (CON-3.17). Latitude and longitude are fields the author chooses; the model does not mark
  them yet (RDM-5.9).

## MAP-3 Base map

- **MAP-3.1.** The base map is one PMTiles file installed by the administrator and served by
  Ceyx in ranges; it is drawn in the browser. Its style is Ceyx's own, every color a token of
  the group `map` of the tokens document (DSG-5.10), in light, dark and the high-contrast
  themes (DSG-1.6); under forced colors it follows DSG-1.7. It stays behind the data: it shows
  land, water, boundaries and main roads, with place labels only for countries, first-level
  regions and populated places; no road shields, buildings or points of interest.
- **MAP-3.2.** Without a base map installed, region maps still draw (the boundaries are the
  map) and point maps draw over a plain ground with the boundaries, if any. The panel says
  that there is no base map; it is not an error.
- **MAP-3.3.** The credit the base map's licence asks for is always shown on the map and in
  print.
- **MAP-3.4.** Place labels use the language of the interface when the file has it; else the
  file's default name.
- **MAP-3.5.** Projection. `projection` is `equal_area`, `mercator` or `globe`.
  1. When the author sets nothing: `equal_area` (the Equal Earth projection, flat, every
     region visible at once) when the map has a `map_regions` layer whose boundary set spans
     more than 90 degrees of longitude (stated when the set is installed); otherwise
     `mercator`. The projection does not change while the reader zooms.
  2. `globe` is only a choice of the author. It is never used in print, in screen mode or in
     a thumbnail: there the map is drawn with the projection of point 1. With reduced motion
     the globe does not turn by itself (DSG-7.3).
  3. In `equal_area` the map is drawn from the boundaries over a plain ground when the base
     map cannot be drawn in that projection (To verify); the panel then does not say "no base
     map".
- **MAP-3.6.** Label glyphs are served by Ceyx: the interface typeface and its fallback
  ranges (DSG-4.8), as glyph files made at build time. A label in a script without glyphs is
  not drawn, and the place keeps its mark.
- **MAP-3.7.** Delivery of map resources. Tiles, glyphs, icons and boundary tiles are named by
  the checksum of their file and served `immutable` with a life of one year; a changed file
  has another name. The server keeps the header and the directories of each PMTiles file in
  memory, at most 64 MiB in all [Default]; tile bytes are read from storage in ranges and are
  never copied to a disk. One view of a map receives at most 2 MB of compressed boundary
  tiles.

## MAP-4 Boundaries and matching

- **MAP-4.1.** A boundary set is installed by the administrator: a name, a file of shapes,
  the property that identifies each shape (a code) and, optionally, other names for each
  shape and the set it sits inside (country, then region, then district), which gives the
  levels of a drill.
- **MAP-4.2.** The author matches a field to a boundary set and to one of its properties
  (`boundary_set` and `property` of the layer, CON-3.17). Matching is exact, after
  Unicode NFC and Unicode simple case folding on both sides, the same in every language, with
  diacritics kept (CNV-4). Codes are preferred to names: the editor offers the code property
  first.
- **MAP-4.3.** The editor shows the match before saving: how many values found a shape, and
  the list of those that did not. For each of these it shows, as a hint for the
  administrator's table of other names, at most three shapes whose name equals the value under
  the search matching of CNV-4 (case and diacritics ignored). A hint is never applied by
  itself: Ceyx never matches by guess.
- **MAP-4.4.** On the map, values without a shape are counted in the panel ("7 values not
  on the map") and listed in its table view with their figures. Shapes without a value are
  drawn as "no data" (the `no-data` pattern of DSG-3.9), distinct from the lowest class.
- **MAP-4.5.** Boundaries are the installation's choice, disputed borders included; Ceyx
  takes no position and draws what was installed.
- **MAP-4.6.** A boundary set is turned into vector tiles when it is installed, simplified
  per zoom level, so a country draws from few points at world scale and exactly when close.
  The browser never receives a whole set. At most 50 MB per set and 20 000 shapes [Default];
  a larger file is refused (`CYX_MAP_TOO_LARGE`).
- **MAP-4.7.** More than one row for one shape (the same name in two provinces, or two
  spellings that fold to the same text). Ceyx may not add them (PRI-2): the shape is not
  colored, it is drawn as "several values", and its rows are listed in the table view.
- **MAP-4.8.** A value that matches more than one shape is "not on the map" (MAP-4.4).
- **MAP-4.9.** The editor reports the cases of MAP-4.7 and MAP-4.8 on the result it shows and
  suggests a code field or adding the parent level to the match. A panel that names a
  boundary set or a property that is not installed shows `CYX_MAP_BOUNDARIES_MISSING` or
  `CYX_MAP_PROPERTY_MISSING`.

## MAP-5 Color and size

- **MAP-5.1.** Regions use one hue from light to dark for an amount, and two hues with a
  neutral middle for a value with a meaningful center (a variation, a difference from
  target). Never a rainbow (VIS-4). Region outlines and text over the scale follow DSG-3.9.
- **MAP-5.2.** Classes (`classes`, CON-3.17). Five when the author sets nothing; the author
  chooses two to nine. The legend always states the ranges in text. Three methods:
  1. `round` (when nothing is set): breaks at round numbers between the smallest and
     the largest value, as an axis is (VIS-2).
  2. `rank`: regions are ranked by value, largest first, as TBL-5.7 ranks (equal values
     share a rank and the next rank is skipped; "no value" has no rank). With n ranked regions
     and C classes, rank r falls in class floor((r − 1) × C ÷ n) + 1, so equal values share a
     class. The legend states the count of regions per class. It is offered only over the
     complete set: every region of the query, with no limit (PRI-2).
  3. `typed`: breaks typed by the author. They stay the same under any filter, and the
     legend says "fixed scale".
- **MAP-5.3.** A bubble's area, not its radius, grows with the value. The legend shows three
  sizes with their values. Negative values cannot be bubbles (CHT-3.3).
- **MAP-5.4.** Advice, never applied by itself: an amount colored by region tends to show
  where the regions are big, so the check suggests a rate (`CYX_CHECK_MAP_AMOUNT`); and in
  the editor, when `round` leaves more than half of the classes empty on
  the result shown, it suggests `rank`.
- **MAP-5.5.** A density has one of two sources, stated in its legend:
  1. `points`: raw points, within the points limit (MAP-6.4), blended by the drawing engine.
     No figure is shown anywhere, on the map, in the legend or in a detail window.
  2. `cells`: the cells of a grid field of the model, each with a queried value.
  "A coarser grid" is offered only when the model has grid fields.

## MAP-6 Queries and limits

- **MAP-6.1.** Up to the number of marks of PRF-3.28, points are drawn with the base map's
  engine; above it, with the engine for very many points (9.4). The look is the same.
- **MAP-6.2.** Speed is a test: moving and zooming the reference map (PRF-2.11) meets the
  budgets PRF-1.12 and PRF-1.13. This chapter holds no number for them.
- **MAP-6.3.** The queries of a map, one set per layer:

  | Need | Query |
  |---|---|
  | Regions | The metric by the region field (and the fields of the levels above, when drilled) |
  | Points; density from points | The metrics by latitude and longitude and the fields of color and detail, as an Arrow stream (CON-10.2) |
  | Density from cells | The weight by the cell field |
  | Flows | The metric by origin and destination |
  | The count, before any of them | The count query of CHT-6.1 |
  | "No data", "several values" and "not on the map" | From the same answer, compared with the boundary set; no other query |

- **MAP-6.4.** The limits. All are [Default] except the last row, which is a constant.

  | Limit | Value | Over it |
  |---|---|---|
  | Points of one layer (points, or density from points or from cells) | 250 000 on a computer; 50 000 on a phone (LAY-1.11) | MAP-6.5 |
  | Points with a detail window on pointer over | 50 000; above, the window opens on click or Enter only | — |
  | Flows | 10 000 | MAP-6.5, with the table offered |
  | Regions drawn | 20 000 | MAP-6.5, with the level above offered |
  | Points alive in one tab, over all layers and maps | 1 000 000 | The layer that would pass it is not drawn (MAP-6.5) |

- **MAP-6.5.** Over a limit nothing of the layer is drawn: no point, no part. The count is
  known first (CHT-6.1); the panel says the count and the limit and offers a density from
  cells where the model has a grid, a filter, and the table view, which pages through
  everything. It is the state `fallback` with reason `over_limit` (CHT-3.4), never `partial`
  (PRI-1).
- **MAP-6.6.** The administrator may raise the points limit of a computer up to 1 000 000,
  and never above the `max_rows` that Accipiter's capabilities state for the person's lane.
  On a public link every limit is also capped by the `max_rows` of the external lane
  (CHT-6.4).
- **MAP-6.7.** At most the number of live maps per page that PRF-3.13 states. A map out of
  view is replaced by its last image, held only in the memory of the window (PRI-14), and its
  graphics context is released; it is drawn again when it returns to view. The check warns
  when a tab holds more than 6 map panels (`CYX_CHECK_TAB_MAPS`).

## MAP-7 Working with a map

- **MAP-7.1.** Select a region or a point, several with the modifier key of SEL-1.2, or an
  area drawn freehand; "select the marks in view" and add or remove per mark give the same
  result without dragging (DSG-5.9). A selection cross-filters like any mark (10.9).
- **MAP-7.2.** Drill on a region goes to the next boundary level inside it (TBL-10), with the
  path in view.
- **MAP-7.3.** "Filter to this area" is a selection, not a filter: a box on the latitude and
  longitude fields of the layer, held in `selections` of the view state (CON-8), shown as a
  chip and cleared like any selection (SEL-4).
- **MAP-7.4.** The reader's position and zoom are part of the view state (CON-8); "Reset"
  returns to the author's.
- **MAP-7.5.** Keyboard. A map is one tab stop. With focus on the map, the arrows move it and
  plus and minus zoom; these keys act only while the map has focus. Enter goes into its
  marks, which then follow VIS-14.5; Escape returns to the map. Regions are reached in the
  order of the table. Above the mark count of VIS-14.6, points are reached through the table
  view only, and the map says so. Every action also has a button.
- **MAP-7.6.** Print follows LAY-2: the map prints as an image at the resolution of LAY-2.4,
  with its legend, credit and scale.
- **MAP-7.7.** With reduced motion the map jumps to a new view instead of flying (DSG-7.3).

## MAP-8 Geographic data and the starter pack

- **MAP-8.1.** Ceyx ships no base map and no boundaries inside the program: they are large,
  they have their own licences, and borders are a choice of each installation (MAP-4.5).
- **MAP-8.2.** Each release publishes one optional file, the starter pack, with exactly: a
  world base map, the boundaries of countries and the boundaries of first-level regions, all
  from open, public sources. It states the licence and the credit of each source and the
  scripts of its place labels.
- **MAP-8.3.** The administrator installs the starter pack with one command (ADM-7) and may
  replace any part with its own. Installing makes the boundary tiles of MAP-4.6 and checks
  every file (`CYX_MAP_FILE_INVALID`).

## Errors

| Code | When | Class | Message | Rule |
|---|---|---|---|---|
| `CYX_MAP_BOUNDARIES_MISSING` | The panel names a boundary set that is not installed | `model_changed` | The boundaries this map uses are not installed. | MAP-4.9 |
| `CYX_MAP_PROPERTY_MISSING` | The panel names a property the boundary set does not have | `model_changed` | The boundaries no longer have the property this map uses. | MAP-4.9 |
| `CYX_MAP_FILE_INVALID` | A base map or boundary file cannot be read when installed | `invalid_document` | The map file cannot be read. | MAP-8.3 |
| `CYX_MAP_TOO_LARGE` | A file over the limits of MAP-4.6 | `limit` | The map file is larger than the limit. | MAP-4.6 |
| `CYX_MAP_RESOURCE_NOT_FOUND` | A tile, glyph or icon is asked by a name that does not exist | `not_found` | Not found. | MAP-3.7 |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A map opened with the network watched | No request to another site; glyphs come from Ceyx | MAP-1.1, MAP-3.6 |
| 2 | 2 000 points close together | Drawn as points; no cluster with a number | MAP-1.2 |
| 3 | 7 values without a shape | Counted on the panel and listed in the table | MAP-4.4 |
| 4 | A region without rows | "No data", not the lowest class | MAP-4.4 |
| 5 | No base map installed | Regions drawn; the panel says there is no base map | MAP-3.2 |
| 6 | Field values in another case than the codes; a value without its accent | The first matched; the second "not on the map", with the shape as a hint | MAP-4.2, MAP-4.3 |
| 7 | A value twice as large | A bubble of twice the area | MAP-5.3 |
| 8 | Classes by rank over 20 regions, no ties, 5 classes | 4 regions per class | MAP-5.2 |
| 9 | 1 200 000 points, limit 250 000 | No point drawn; "1 200 000 points, limit 250 000"; a filter and the table offered; state `fallback` | MAP-6.5 |
| 10 | Pan and zoom | No new query | MAP-1.4 |
| 11 | "Filter to this area" | A selection chip with the box; other panels follow; no filter is added | MAP-7.3 |
| 12 | Drill on a country | Its regions, from the next boundary set | MAP-7.2 |
| 13 | Screen reader | Name and description; the table as the next control | MAP-1.5 |
| 14 | The reference map, scripted pan and zoom | PRF-1.12 and PRF-1.13 met | MAP-6.2 |
| 15 | World boundary set, nothing set by the author | Flat `equal_area`; every country visible | MAP-3.5 |
| 16 | `globe` chosen, then print and screen mode | Flat projection in both | MAP-3.5 |
| 17 | "La Paz" and "LA PAZ" as two rows | Shape drawn as "several values"; both rows in the table; no sum | MAP-4.7 |
| 18 | A value equal to the name of two shapes | "Not on the map" | MAP-4.8 |
| 19 | Classes by rank, 20 regions, two tied at rank 4 | Both in class 1; the legend states the counts | MAP-5.2 |
| 20 | Fixed breaks, then a filter | Same breaks; legend says "fixed scale" | MAP-5.2 |
| 21 | Density from points | No figure anywhere; legend says "from points" | MAP-5.5 |
| 22 | 60 000 points on a phone | Not drawn; count and limit 50 000 | MAP-6.4 |
| 23 | Points limit set to 2 000 000 in the configuration | Refused by `ceyx check`: the most is 1 000 000 | MAP-6.6 |
| 24 | Three layers of 400 000 points each, limit raised to 500 000 | Two drawn; the third says the tab limit of 1 000 000 | MAP-6.4 |
| 25 | A long page with 10 maps | At most the number of PRF-3.13 alive; the others show their last image | MAP-6.7 |
| 26 | The same tile asked twice | Second served from the browser's cache (`immutable`) | MAP-3.7 |
| 27 | Keyboard: arrows on the map, Enter, arrows | The map moves; then marks are visited in table order | MAP-7.5 |
| 28 | Starter pack installed | World base map, countries and first-level regions present, with credits | MAP-8.2 |
| 29 | A boundary set of 60 MB | `CYX_MAP_TOO_LARGE` | MAP-4.6 |
| 30 | Public link, lane of 100 000 rows, 150 000 points | Not drawn; limit said is 100 000 | MAP-6.6 |

## To verify

- Whether MapLibre GL JS draws the base map in the Equal Earth projection, and its globe view
  with the engine for very many points drawn over it (MAP-3.5).
- The licences and credits of the sources of the starter pack (MAP-8.2).
