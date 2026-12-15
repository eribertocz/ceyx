<!-- Components drawn under a screen that provides the Spanish catalog (DSG-10.2). -->
<script lang="ts">
  import { Button, IconButton, provideCatalog } from "../../src/base_components";
  import { catalogOf } from "../../src/texts";

  provideCatalog(catalogOf("es"));
</script>

<Button text="common.continue" onActivate={() => {}} />
<IconButton text="common.close" icon="x" onActivate={() => {}} />
