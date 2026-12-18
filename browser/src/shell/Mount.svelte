<!--
  Where the Shell mounts its root into the page: the one place that hands a component to the
  framework, so that the logic that starts the Shell stays plain TypeScript (ENG-1.4).
-->
<script module lang="ts">
  import { mount, unmount } from "svelte";

  import type { RootProperties } from "./properties";
  import Root from "./Root.svelte";

  /** Mounts the root of the Shell, with `properties`, into `target`; returns what removes it. */
  export function mountRoot(target: HTMLElement, properties: RootProperties): () => void {
    const root = mount(Root, { target, props: properties });
    return () => {
      void unmount(root);
    };
  }
</script>
