<script lang="ts">
  import { api, errorText, fmt } from "../lib/api";
  import type { SetComparison } from "../lib/types";
  import Price from "./Price.svelte";
  import { go } from "../lib/nav.svelte";

  let { slug }: { slug: string } = $props();
  let data = $state<SetComparison | null>(null);
  let error = $state<string | null>(null);

  $effect(() => {
    data = null;
    error = null;
    api.compareSet(slug).then((d) => (data = d)).catch((e) => (error = errorText(e)));
  });

  function verdictText(d: SetComparison): string {
    const v = d.verdict;
    switch (v.kind) {
      case "BuyParts":
        return `Conviene comprar las partes por separado: ahorras ${fmt(v.saves)} p.`;
      case "BuySet":
        return `Conviene comprar el set completo: ahorras ${fmt(v.saves)} p.`;
      case "Same":
        return "El set y las partes cuestan lo mismo.";
      case "NoSetSellers":
        return "Nadie conectado vende el set completo ahora; las partes suman lo de abajo.";
      case "MissingParts": {
        const names = d.parts.filter((p) => v.slugs.includes(p.slug)).map((p) => p.name_en);
        return `Falta vendedor conectado para: ${names.join(", ")}.`;
      }
    }
  }
</script>

<section class="panel" aria-labelledby="set-title">
  <h3 id="set-title">¿Set completo o partes?</h3>
  {#if error}
    <p class="muted">{error}</p>
  {:else if !data}
    <p class="muted">Calculando precios de las partes…</p>
  {:else}
    <p class={["verdict", { good: data.verdict.kind === "BuyParts" || data.verdict.kind === "BuySet" }]}>{verdictText(data)}</p>
    <table>
      <tbody>
        <tr class="total">
          <th scope="row">Set completo</th>
          <td><Price value={data.set_price} /></td>
        </tr>
        {#each data.parts as p (p.slug)}
          <tr>
            <th scope="row">
              <button class="partlink" onclick={() => go({ name: "item", slug: p.slug })} title="Ver vendedores de {p.name_en}">
                {p.name_en}{#if p.quantity > 1}<span class="muted"> ×{p.quantity}</span>{/if}
              </button>
            </th>
            <td><Price value={p.unit_price === null ? null : p.unit_price * p.quantity} /></td>
          </tr>
        {/each}
        <tr class="total">
          <th scope="row">Partes por separado</th>
          <td><Price value={data.parts_total} /></td>
        </tr>
      </tbody>
    </table>
  {/if}
</section>

<style>
  .panel {
    padding: var(--s4);
    border: 1px solid var(--line);
    border-radius: var(--r-md);
    background: var(--deep);
  }
  h3 {
    margin: 0 0 var(--s2);
    font: 600 var(--t-md) / 1.3 var(--font-display);
  }
  .verdict {
    margin: 0 0 var(--s3);
  }
  .verdict.good {
    color: var(--gold);
  }
  .muted {
    color: var(--muted);
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--t-sm);
  }
  th {
    text-align: left;
    font-weight: 400;
    padding: var(--s1) 0;
  }
  td {
    text-align: right;
  }
  .total th {
    font-weight: 600;
  }
  .total {
    border-top: 1px solid var(--line);
  }
  .partlink {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .partlink:hover,
  .partlink:focus-visible {
    color: var(--gold);
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
