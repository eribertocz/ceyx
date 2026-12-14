/**
 * No flashing (DSG-7.4): nothing flashes more than three times in any second, and a movement
 * that starts by itself, lasts more than 5 s and is shown beside other content can be paused,
 * stopped or hidden. Times are given by the caller, in milliseconds (ENG-4.2).
 */

/** The most flashes in any one second. */
const MOST_FLASHES = 3;

/** One second, in milliseconds. */
const SECOND = 1000;

/** The longest a movement may last before it needs a pause control, in milliseconds. */
const LONGEST_WITHOUT_PAUSE = 5000;

/**
 * Whether a flash may start `at`, after the flashes that started at `previous` (in any order):
 * not when three of them started in the second before it.
 */
export function mayFlash(previous: readonly number[], at: number): boolean {
  const withinTheSecond = previous.filter((time) => time <= at && at - time < SECOND);
  return withinTheSecond.length < MOST_FLASHES;
}

/** A movement of the interface. */
export interface Movement {
  /** It starts without the person asking for it. */
  readonly startsByItself: boolean;
  /** It is shown beside other content. */
  readonly besideOtherContent: boolean;
  /** How long it lasts, in milliseconds. */
  readonly lastsMilliseconds: number;
}

/** Whether `movement` must offer a way to pause, stop or hide it. */
export function needsPauseControl(movement: Movement): boolean {
  return (
    movement.startsByItself &&
    movement.besideOtherContent &&
    movement.lastsMilliseconds > LONGEST_WITHOUT_PAUSE
  );
}
