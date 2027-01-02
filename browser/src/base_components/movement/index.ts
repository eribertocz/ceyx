/**
 * The grammar of movement of the application (UXQ-5.1), the only place that moves anything:
 * `movement.css` for what a style can say, and these scripts for what needs the old place of a
 * thing.
 */
import "./movement.css";

export { dialogMovement } from "./dialog";
export { KEY_ATTRIBUTE, ListMovement } from "./list";
export { figureChanges, markMoves, marksGrow, onMarksShow } from "./marks";
export { play, type MovementPlayed, type MovementState } from "./play";
export {
  choicesArrive,
  putAtHeight,
  screenArrives,
  showMark,
  slideFrom,
  slideMark,
  slideOnceDrawn,
  type LitRow,
  type Place,
} from "./slide";
