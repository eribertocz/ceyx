<!--
  A menu with two link items and an act, for components test case 8: it shows the address of the
  link last followed, which it keeps from leaving the test page, and the act last done.
-->
<script lang="ts">
  import { MenuButton } from "../../src/base_components";

  let followed = $state("");
  let acted = $state("");

  function follow(event: MouseEvent): void {
    const target = event.target;
    const link = target instanceof Element ? target.closest("a[href]") : null;
    if (link !== null) {
      event.preventDefault();
      followed = link.getAttribute("href") ?? "";
    }
  }
</script>

<svelte:document onclick={follow} />

<output data-testid="followed">{followed}</output>
<output data-testid="acted">{acted}</output>
<MenuButton
  text="frame.more"
  acts={[
    { href: "https://help.example.org/start", text: "frame.menu.help" },
    { href: "#shortcuts", text: "frame.menu.shortcuts" },
    { value: "sign-out", text: "frame.menu.sign_out" },
  ]}
  onAct={(value) => (acted = value)}
/>
