// The fixture of the frame on the test page, at `/?fixture=frame`: the root of the Shell, drawn
// over the design layer as the application draws it, with installation values the address gives:
// `name=<name>`, `logo=<path>` (a logo for light themes), `help=<address>`, `development=1` and
// `protocol=<protocol>` (`h2` when absent), in the language of the browser's locale and the
// theme its appearance gives. `path=<path>` names the screen (`/` when absent). With `shortcuts=1` it is
// the frame of a screen that has shortcuts.
import { mount } from "svelte";

import { themeOf } from "../../../src/design_layer";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { Root } from "../../../src/shell";
import { catalogOf } from "../../../src/texts";
import { adoptDesign } from "./design";
import WithShortcuts from "./WithShortcuts.svelte";

/** The installation values the address gives, in `language`. */
function installationOf(parameters: URLSearchParams, language: "en" | "es"): InstallationDocument {
  const name = parameters.get("name");
  const logo = parameters.get("logo");
  const help = parameters.get("help");
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: parameters.get("development") === "1",
    language,
    locale: language === "es" ? "es-ES" : "en-US",
    ...(name === null ? {} : { name }),
    ...(logo === null ? {} : { logo_light: logo }),
    ...(help === null ? {} : { help }),
  };
}

/** Draws the frame on `target` with the values of `parameters`. */
export function mountFrame(target: HTMLElement, parameters: URLSearchParams): void {
  adoptDesign();
  const root = document.documentElement;
  const theme = themeOf(
    { theme: "system" },
    {
      prefersDark: matchMedia("(prefers-color-scheme: dark)").matches,
      prefersMoreContrast: matchMedia("(prefers-contrast: more)").matches,
    },
  );
  const language = navigator.language.startsWith("es") ? "es" : "en";
  root.dataset["theme"] = theme;
  root.dataset["density"] = "comfortable";
  root.lang = language;
  document.body.style.margin = "0";
  if (parameters.get("shortcuts") === "1") {
    mount(WithShortcuts, { target, props: { catalog: catalogOf(language) } });
    return;
  }
  mount(Root, {
    target,
    props: {
      installation: installationOf(parameters, language),
      protocol: parameters.get("protocol") ?? "h2",
      theme,
      path: parameters.get("path") ?? "/",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
    },
  });
}
