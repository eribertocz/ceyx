// The fixture of the Sign-in screen on the test page, at `/?fixture=signin`: the root of the
// Shell, not signed in, drawn over the design layer as the application draws it, in the language
// of the browser's locale and the theme its appearance gives. The address gives the installation
// values `name=<name>`, `logo=<path>` (light themes) and `logo_dark=<path>`, and the notice of a
// failed sign-in as the fragment of CON-43.4 gives it: `code=<code>`, `request=<id>` and
// `retry=<seconds>`, and `issuers=<count>` identity providers (REL-6.1). Each address the button goes to is written in the output `left`.
import { mount } from "svelte";

import { themeOf } from "../../../src/design_layer";
import type { InstallationDocument } from "../../../src/server_client/calls/index";
import { issuersOf } from "../../shell/screens/delivery";
import { Root } from "../../../src/shell";
import { type Issuer, noticeOfFragment, signInAddress } from "../../../src/shell/signin";
import { catalogOf } from "../../../src/texts";
import { parseIdentifier } from "../../../src/contracts";
import { adoptDesign } from "./design";

/** The installation values the address gives, in `language`. */
function installationOf(parameters: URLSearchParams, language: "en" | "es"): InstallationDocument {
  const name = parameters.get("name");
  const logo = parameters.get("logo");
  const logoDark = parameters.get("logo_dark");
  const issuers = issuersGiven(Number(parameters.get("issuers") ?? "1"));
  return {
    contract: "ceyx.installation",
    contract_version: "1.0.0",
    development: false,
    language,
    locale: language === "es" ? "es-ES" : "en-US",
    ...(name === null ? {} : { name }),
    ...(logo === null ? {} : { logo_light: logo }),
    ...(logoDark === null ? {} : { logo_dark: logoDark }),
    ...(issuers.length === 0 ? {} : { issuers }),
  };
}

/** The invented identity providers of an installation of `count`, as the contract is read. */
function issuersGiven(count: number): NonNullable<InstallationDocument["issuers"]> {
  const given = (issuersOf(count)["issuers"] ?? []) as readonly { id: string; name: string }[];
  return given.flatMap(({ id, name }) => {
    const parsed = parseIdentifier(id);
    return parsed === undefined ? [] : [{ id: parsed, name }];
  });
}

/** The fragment of a failed sign-in the address gives, without its `#signin?`. */
function fragmentOf(parameters: URLSearchParams): string {
  const fragment = new URLSearchParams();
  for (const name of ["code", "request", "retry"]) {
    const value = parameters.get(name);
    if (value !== null) {
      fragment.set(name, value);
    }
  }
  return `#signin?${fragment.toString()}`;
}

/** Draws the Sign-in screen on `target` with the values of `parameters`. */
export function mountSignIn(target: HTMLElement, parameters: URLSearchParams): void {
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
  const left = document.createElement("output");
  left.dataset["testid"] = "left";
  document.body.append(left);
  mount(Root, {
    target,
    props: {
      installation: installationOf(parameters, language),
      protocol: "h2",
      theme,
      path: "/",
      catalog: catalogOf(language),
      onSignOut: () => undefined,
      signIn: {
        language,
        notice: noticeOfFragment(fragmentOf(parameters)),
        // It never comes: the mark that moves while the screen leaves (IDY-3.2), a picture no test
        // can hold still, is seen on the application as it is released.
        wait: () => new Promise(() => undefined),
        onSignIn: (issuer?: Issuer) => {
          left.append(`${signInAddress("/", issuer)}\n`);
        },
      },
    },
  });
}
