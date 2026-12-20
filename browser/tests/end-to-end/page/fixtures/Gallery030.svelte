<!--
  Every base component of 0.3.0 in each of its states, for the tests of the components by
  keyboard, by pointer, by the automatic checker and by image. Each part is a region the tests
  find by its test id; `last` and `announced` show what was done last. The labels are texts of the
  catalog that stand for those the screens will give; the names of folders and files are invented.
-->
<script lang="ts">
  import {
    Breadcrumb,
    Card,
    Checkbox,
    FileChooser,
    ListWithColumns,
    LoadMore,
    RadioGroup,
    SearchField,
    SegmentedControl,
    TextField,
    Tree,
    type Sort,
    type TreeNode,
  } from "../../../../src/base_components";
  import type { IconName } from "../../../../src/icons";

  type Name = { readonly text: { readonly content: string }; readonly icon?: IconName };

  let last = $state("");
  let announced = $state("");
  let searches = $state(0);
  let checked = $state(false);
  let radio = $state<"on" | "off" | "system">("on");
  let name = $state("Sales of the north");
  let long = $state("a".repeat(181));
  let density = $state("dashboard");
  let sort = $state<Sort<"name" | "size"> | undefined>(undefined);
  let loaded = $state(50);
  let chosen = $state<File | undefined>(undefined);
  let chosenAlready = $state<File | undefined>(new File([new Uint8Array(2_400)], "sales.zip"));
  let opened = $state<readonly string[]>([]);

  function folder(id: string, text: string, children?: readonly TreeNode<Name>[]): TreeNode<Name> {
    return {
      id,
      name: { text: { content: text }, icon: "folder" },
      hasChildren: children !== undefined,
      children,
    };
  }

  const tree = $derived<readonly TreeNode<Name>[]>([
    folder("company", "Company", [
      folder("sales", "Sales", [folder("north", "North", []), folder("south", "South")]),
      { ...folder("finance", "Finance"), hasChildren: true },
    ]),
    folder("personal", "Personal"),
  ]);

  const rows = Array.from({ length: 100_000 }, (_, index) => ({
    key: `item-${String(index + 1)}`,
    name: `Item ${String(index + 1)}`,
    size: String((index + 1) * 3),
  }));
  const columns = [
    { key: "name", header: "preferences.language", sortable: true },
    { key: "size", header: "preferences.density" },
  ] as const;
  const empty = {
    cause: "home.empty",
    action: "notice.go_home",
    onAction: () => (last = "go home"),
  } as const;
</script>

<output data-testid="last">{last}</output>
<output data-testid="announced">{announced}</output>
<output data-testid="searches">{searches}</output>

<section class="part" data-testid="checkboxes">
  <Checkbox label="preferences.high_contrast" {checked} onChange={(value) => (checked = value)} />
  <Checkbox label="preferences.reduced_motion" checked={true} onChange={() => {}} />
  <Checkbox label="preferences.density" checked="mixed" onChange={() => {}} />
  <Checkbox label="preferences.theme" checked={false} disabled onChange={() => {}} />
</section>
<section class="part" data-testid="radio-group">
  <RadioGroup
    label="preferences.theme"
    options={[
      { value: "on", text: "preferences.on", sentence: "preferences.high_contrast.hint" },
      { value: "off", text: "preferences.off", sentence: "preferences.reduced_motion.hint" },
      {
        value: "system",
        text: "preferences.as_system",
        sentence: "preferences.density.hint",
        disabled: true,
      },
    ]}
    value={radio}
    onChoose={(value) => (radio = value)}
  />
</section>
<section class="part" data-testid="text-fields">
  <TextField label="preferences.language" value={name} onInput={(value) => (name = value)} />
  <TextField
    label="preferences.formats"
    value={long}
    limit={200}
    onInput={(value) => (long = value)}
  />
  <TextField
    label="preferences.theme"
    value="x"
    error={{ key: "component.file.too_large", arguments: { size: "5 MB" } }}
    onInput={() => {}}
  />
  <TextField label="preferences.density" value="Sales" status="read-only" onInput={() => {}} />
  <TextField label="preferences.sessions" value="Sales" status="disabled" onInput={() => {}} />
</section>
<section class="part" data-testid="search-fields">
  <SearchField
    label="frame.more"
    onSearch={(text) => {
      searches += 1;
      last = `search ${text}`;
    }}
  />
  <SearchField label="frame.menu.help" loading onSearch={() => {}} />
</section>
<section class="part" data-testid="tree">
  <Tree
    label="frame.bar.label"
    nodes={tree}
    selected="north"
    onChoose={(id) => (last = `chose ${id}`)}
    onOpen={(id) => (opened = [...opened, id])}
  />
</section>
<section class="part wide" data-testid="list">
  <ListWithColumns
    label="frame.more"
    {columns}
    items={rows}
    keyOf={(item) => item.key}
    {sort}
    onSort={(next) => (sort = next)}
    selected={["item-2"]}
    rowsInView={5}
    {empty}
  >
    {#snippet cell(item, column)}
      {column === "name" ? item.name : item.size}
    {/snippet}
  </ListWithColumns>
</section>
<section class="part wide" data-testid="list-states">
  <ListWithColumns label="frame.menu.help" {columns} items={[]} keyOf={() => ""} loading {empty}>
    {#snippet cell()}{/snippet}
  </ListWithColumns>
  <ListWithColumns label="frame.menu.shortcuts" {columns} items={[]} keyOf={() => ""} {empty}>
    {#snippet cell()}{/snippet}
  </ListWithColumns>
</section>
<section class="part" data-testid="cards">
  <Card title={{ content: "Sales" }} level={2}>
    <Breadcrumb
      path={[
        { name: { content: "Company" }, href: "#company" },
        { name: { content: "Sales" }, href: "#sales" },
        { name: { content: "North" }, href: "#north" },
      ]}
    />
  </Card>
  <Card title={{ content: "Finance" }} level={2} />
</section>
<section class="part" data-testid="load-more">
  <p>{loaded}</p>
  <LoadMore
    count={{ count: 50, shown: "50" }}
    onLoad={async () => {
      loaded += 50;
      return { count: 50, shown: "50" };
    }}
    announce={(words) => (announced = words)}
  />
</section>
<section class="part" data-testid="file-choosers">
  <FileChooser
    label="preferences.language"
    kinds={{ endings: [".zip"], shown: "ZIP" }}
    largestBytes={5_000_000}
    formats="en-US"
    {chosen}
    onChoose={(file) => (chosen = file)}
  />
  <FileChooser
    label="preferences.formats"
    kinds={{ endings: [".zip"], shown: "ZIP" }}
    largestBytes={5_000_000}
    formats="en-US"
    chosen={chosenAlready}
    onChoose={(file) => (chosenAlready = file)}
  />
  <FileChooser
    label="preferences.theme"
    kinds={{ endings: [".zip"], shown: "ZIP" }}
    largestBytes={5_000_000}
    formats="en-US"
    chosen={undefined}
    error={{ key: "component.file.too_large", arguments: { size: "5 MB" } }}
    onChoose={() => {}}
  />
  <FileChooser
    label="preferences.density"
    kinds={{ endings: [".zip"], shown: "ZIP" }}
    largestBytes={5_000_000}
    formats="en-US"
    chosen={undefined}
    disabled
    onChoose={() => {}}
  />
</section>
<section class="part wide" data-testid="segmented-narrow">
  <SegmentedControl
    label="preferences.density"
    options={[
      { value: "system", text: "preferences.as_system" },
      { value: "dashboard", text: "preferences.density.dashboard" },
      { value: "comfortable", text: "preferences.density.comfortable" },
      { value: "compact", text: "preferences.density.compact" },
    ]}
    value={density}
    onChoose={(value) => (density = value)}
  />
</section>
<p data-testid="opened">{opened.join(" ")}</p>

<style>
  .part {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    gap: var(--space-16);
    padding: var(--space-4);
  }

  .wide {
    flex-direction: column;
    align-self: stretch;
  }

  .wide > :global(*) {
    align-self: stretch;
  }
</style>
