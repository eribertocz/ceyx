/**
 * A read tried again after the limit (NAV-16.5, ADM-5.2): while the browser waits as PRF-5.2
 * says, the polite live region says `frame.retrying` once, with the whole seconds to wait, rounded
 * up. When the second read succeeds nothing more is said; when it fails, the place of the read
 * shows the Error state with the text of its code and `common.retry`.
 */
import type { Text } from "../../base_components";
import type { RetryListener } from "../../server_client/index";

/** What the polite live region says while the read waits `seconds`. */
export function retryingText(seconds: number, shown: (count: number) => string): Text {
  const whole = Math.ceil(seconds);
  return { key: "frame.retrying", arguments: { seconds: { count: whole, shown: shown(whole) } } };
}

/** The listener of the server client that says `frame.retrying` through `say`, in `formats`. */
export function retryingListener(say: (text: Text) => void, formats: string): RetryListener {
  const number = new Intl.NumberFormat(formats);
  return (seconds) => {
    say(retryingText(seconds, (count) => number.format(count)));
  };
}
