<!--
  A Card holding a Load more and a Breadcrumb of three invented folders, for the tests of those
  components; `announced` shows what Load more said.
-->
<script lang="ts">
  import { Breadcrumb, Card, LoadMore } from "../../src/base_components";

  let announced = $state<string[]>([]);
  let pages = $state(1);
</script>

<Card title={{ content: "Sales" }} level={2}>
  <Breadcrumb
    path={[
      { name: { content: "Company" }, href: "/folders/company" },
      { name: { content: "Sales" }, href: "/folders/sales" },
      { name: { content: "North" }, href: "/folders/north" },
    ]}
  />
  <p data-testid="pages">{pages}</p>
  <LoadMore
    count={{ count: 50, shown: "50" }}
    onLoad={async () => {
      pages += 1;
      return { count: 50, shown: "50" };
    }}
    announce={(words) => (announced = [...announced, words])}
  />
</Card>
<output data-testid="announced">{announced.join("|")}</output>
