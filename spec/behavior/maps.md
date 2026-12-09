# 16. Maps

Map panels: what they show, where the base map and the boundaries come from, the queries and
the limits. Quality of drawing and motion is 10.6. It builds on the scope (maps), PRI-2
and 6.3 (no third-party service).

## MAP-1 Principles

- **MAP-1.1.** Nothing leaves. The base map, the boundaries, the fonts and the icons of a
  map are served by Ceyx from its own storage. A map never asks another site for anything,
  and no place name or coordinate is sent anywhere to be located.
- **MAP-1.2.** A map draws what a query answered (CHT-1.2). Ceyx does not group points into
  clusters with a count, because that count would be a figure nobody asked the model for.
- **MAP-1.3.** Nothing is dropped in silence: a value that has no place on the map is
  counted and listed (MAP-4.4).
- **MAP-1.4.** Moving and zooming the map never changes data. Filtering by the area in view
  is an explicit act.
- **MAP-1.5.** Every map has a table view with the same figures, and is read by a screen
  reader as that table (CHT-1.5).

## MAP-2 Types

| Type | Shows | Places |
|---|---|---|
| `map_regions` | Regions colored by a value | value; region (a field matched to a boundary set); levels for drill |
| `map_points` | A point or a bubble per place | latitude; longitude; size; color by; detail |
| `map_density` | Where points concentrate, as intensity of color, with no figures | latitude; longitude; weight |
| `map_flows` | Arcs between an origin and a destination, width by value | from (latitude, longitude or region); to; value |

- **MAP-2.1.** One map panel holds up to three layers of these types over the same base map
  [Default], each with its own legend entry, shown or hidden by the reader.
- **MAP-2.2.** Grouping points by a grid or by distance comes from the model (a field of the
  cell), never from the browser (MAP-1.2). Until the model gives it, many points are shown
  as points or as density.

## MAP-3 Base map

- **MAP-3.1.** The base map is one PMTiles file installed by the administrator and served by
  Ceyx in ranges; it is drawn in the browser. Its style (land, water, roads, labels) is
  Ceyx's own, in light, dark and high contrast, from the design tokens, and stays behind
  the data: muted, with few labels.
- **MAP-3.2.** Without a base map installed, region maps still draw (the boundaries are the
  map) and point maps draw over a plain ground with the boundaries, if any. The panel says
  that there is no base map; it is not an error.
- **MAP-3.3.** The credit the base map's licence asks for is always shown on the map and in
  print.
- **MAP-3.4.** Place labels use the language of the interface when the file has it.
- **MAP-3.5.** At world scale a region map is drawn as a globe, so that areas far from the
  equator are not enlarged; from country scale down, flat.

## MAP-4 Boundaries and matching

- **MAP-4.1.** A boundary set is installed by the administrator: a name, a file of shapes,
  the property that identifies each shape (a code) and, optionally, other names for each
  shape and the set it sits inside (country, then region, then district), which gives the
  levels of a drill.
- **MAP-4.2.** The author matches a field to a boundary set and to one of its properties.
  Matching is by exact text (Unicode NFC, without case); codes are preferred to names.
- **MAP-4.3.** The editor shows the match before saving: how many values found a shape, and
  the list of those that did not, with the nearest names as a hint for the administrator's
  table of other names. Ceyx never matches by guess.
- **MAP-4.4.** On the map, values without a shape are counted in the panel ("7 values not
  on the map") and listed in its table view with their figures. Shapes without a value are
  drawn as "no data", distinct from the lowest class.
- **MAP-4.5.** Boundaries are the installation's choice, disputed borders included; Ceyx
  takes no position and draws what was installed.
- **MAP-4.6.** A boundary set is simplified by zoom when installed, so a country draws fast
  at world scale and exact when close. At most 50 MB per set and 20 000 shapes [Default].

## MAP-5 Color and size

- **MAP-5.1.** Regions use one hue from light to dark for an amount, and two hues with a
  neutral middle for a value with a meaningful center (a variation, a difference from
  target). Never a rainbow (10.6).
- **MAP-5.2.** Classes. Five by default; breaks at round numbers between the smallest and
  the largest value, as an axis is (10.6); or by rank, the same number of regions per class
  (PRI-2, rank); or breaks typed by the author. The legend states the ranges.
- **MAP-5.3.** A bubble's area, not its radius, grows with the value. The legend shows three
  sizes with their values. Negative values cannot be bubbles (CHT-3.3).
- **MAP-5.4.** Advice of the check: an amount colored by region tends to show where the
  regions are big; the check suggests a rate when the model has one for that metric. It is
  advice, never applied by itself.

## MAP-6 Queries and limits

| Need | Query |
|---|---|
| Regions | The metric by the region field (and the fields of the levels above, when drilled) |
| Points, density | The metrics by latitude and longitude and the fields of color and detail, as an Arrow stream |
| Flows | The metric by origin and destination |
| "No data" and counts of MAP-4.4 | From the same answer, compared with the boundary set |

| Limit [Default] | Value | Over it |
|---|---|---|
| Points | 1 000 000 (4.1) | Not drawn in part: the map says the count and the limit and offers density or a filter |
| Density | 1 000 000 cells asked grouped; the points behind them have no limit | The same, with a coarser grid offered |
| Points with their own detail window | 50 000; above, the window opens on click only | — |
| Flows | 10 000 | The same, with the table offered |
| Regions drawn | 20 000 | The same, with the level above offered |

- **MAP-6.1.** Up to 5 000 points are drawn with the base map's engine; above, with the
  engine for very many points (CHT-2.4). The look is the same.
- **MAP-6.2.** Speed is a test: moving and zooming a map of 1 000 000 points holds 60 frames
  per second on the reference machine (scope).

## MAP-7 Working with a map

- Select a region or a point, several with the modifier key, or an area drawn freehand; it
  cross-filters like any mark (10.9).
- Drill on a region goes to the next boundary level inside it (TBL-10), with the path in view.
- "Filter to this area" sets a range filter on latitude and longitude, shown as a chip (10.5).
- The reader's position and zoom are part of the view state (CON-8); "Reset" returns to the
  author's.
- Keyboard: regions and points are reached in the order of the table; arrows move the map,
  plus and minus zoom; every action has a button.
- Print: the map prints as an image at print resolution, with its legend, credit and scale.

## Errors

| Code | When | Class |
|---|---|---|
| `CYX_MAP_BOUNDARIES_MISSING` | The panel names a boundary set that is not installed | `model_changed` |
| `CYX_MAP_FILE_INVALID` | A base map or boundary file cannot be read when installed | `invalid_document` |
| `CYX_MAP_TOO_LARGE` | A file over the limits of MAP-4.6 | `limit` |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A map opened with the network watched | No request to another site | MAP-1.1 |
| 2 | 2 000 points close together | Drawn as points; no cluster with a number | MAP-1.2 |
| 3 | 7 values without a shape | Counted on the panel and listed in the table | MAP-4.4 |
| 4 | A region without rows | "No data", not the lowest class | MAP-4.4 |
| 5 | No base map installed | Regions drawn; the panel says there is no base map | MAP-3.2 |
| 6 | Field values in another case than the codes | Matched | MAP-4.2 |
| 7 | A value twice as large | A bubble of twice the area | MAP-5.3 |
| 8 | Classes by rank over 20 regions | 4 regions per class | MAP-5.2 |
| 9 | 1 200 000 points | "Partial", 200 000 missing, offers a filter | MAP-6 |
| 10 | Pan and zoom | No new query | MAP-1.4 |
| 11 | "Filter to this area" | A chip with the range; other panels follow | MAP-7 |
| 12 | Drill on a country | Its regions, from the next boundary set | MAP-7 |
| 13 | Screen reader | The map is read as its table | MAP-1.5 |
| 14 | 1 000 000 points, scripted pan and zoom | 60 frames per second | MAP-6.2 |

## Geographic data

Ceyx ships no base map and no boundaries inside the program: they are large, they have their
own licences, and borders are a choice of each installation. Each release also
publishes an optional starter pack (a world base map and country boundaries from open,
public sources), which the administrator may install with one command and replace with its own.

## To verify

- The globe view of MapLibre GL JS 6 with the engine for very many points drawn over it.
- The licences and credits of the sources of the starter pack.
- Whether the model marks a field as latitude, longitude or region (CHT-5; RDM-5.9).
