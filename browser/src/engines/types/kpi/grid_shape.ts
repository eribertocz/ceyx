/** The shape of a grid of cards: the one that gives its cards the most room (KPI-1.13). */
import type { Box } from "../../panel/size_class";

/** The columns and the rows of a grid of cards. */
export interface GridShape {
  readonly columns: number;
  readonly rows: number;
}

/** How much wider than high a card reads best. */
const BEST_SHAPE = 1.6;

/** The shape of a grid of `count` cards in `room`, with `gap` between them. */
export function gridShape(
  count: number,
  room: Box,
  classOf: (box: Box) => number,
  gap = 0,
): GridShape {
  const shapes = Array.from({ length: count }, (_, index) => {
    const columns = index + 1;
    const rows = Math.ceil(count / columns);
    const width = (room.width - gap * (columns - 1)) / columns;
    const height = (room.height - gap * (rows - 1)) / rows;
    const empty = columns * rows - count;
    const away = Math.abs(Math.log(width / Math.max(height, 1) / BEST_SHAPE));
    return { columns, rows, order: [classOf({ width, height }), empty, away] };
  });
  shapes.sort((one, other) => {
    const at = one.order.findIndex((value, place) => value !== other.order[place]);
    return at < 0 ? 0 : (one.order[at] ?? 0) - (other.order[at] ?? 0);
  });
  const [best = { columns: 1, rows: count }] = shapes;
  return { columns: best.columns, rows: best.rows };
}
