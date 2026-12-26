<!--
  A List with columns of `count` invented rows, for the tests of the list: a name and a number
  of each row, sortable by name.
-->
<script lang="ts">
  import { ListWithColumns, type Sort } from "../../src/base_components";

  interface Properties {
    count: number;
    /** The number of the first row. */
    first?: number;
    loading?: boolean;
    selected?: readonly string[];
    onSort?: (sort: Sort<"name" | "size">) => void;
    onEmpty?: () => void;
  }

  const {
    count,
    first = 0,
    loading = false,
    selected = [],
    onSort,
    onEmpty = () => {},
  }: Properties = $props();

  let sort = $state<Sort<"name" | "size"> | undefined>(undefined);
  const items = $derived(
    Array.from({ length: count }, (_, place) => {
      const index = first + place;
      return { key: `row-${String(index)}`, index };
    }),
  );
</script>

<ListWithColumns
  label="frame.more"
  columns={[
    { key: "name", header: "preferences.language", sortable: true },
    { key: "size", header: "preferences.density" },
  ]}
  {items}
  keyOf={(item) => item.key}
  {sort}
  onSort={(next) => {
    sort = next;
    onSort?.(next);
  }}
  {loading}
  {selected}
  empty={{ cause: "home.favorites.empty", action: "notice.go_home", onAction: onEmpty }}
>
  {#snippet cell(item, column)}
    {column === "name" ? `Item ${String(item.index)}` : String(item.index * 3)}
  {/snippet}
</ListWithColumns>
