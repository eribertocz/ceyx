// The format of the browser code (ENG-3.3): Prettier with its Svelte plugin. `npm run format`
// fails when a file is not in this form; `npx prettier --write .` puts every file in it. The line
// width is the one of `rustfmt`, so the server and the browser read alike.

/** @type {import("prettier").Config} */
const configuration = {
  plugins: ["prettier-plugin-svelte"],
  printWidth: 100,
};

export default configuration;
