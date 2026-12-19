<script>
  import Icon from './Icon.svelte'

  let { stats, mode } = $props()
  const methods = { keyword: 'Lexical', similarity: 'Semantic', hybrid: 'Hybrid' }
  const count = (n, noun) => n.toLocaleString() + ' ' + noun + (n === 1 ? '' : 's')
  const stages = { prepare: 'Prepare', lexical: 'Lexical', semantic: 'Semantic', rerank: 'Rerank', files: 'Rank files' }
  const time = ms => ms < 1 ? Math.round(ms * 1000) + ' µs' : ms.toLocaleString(undefined, { maximumFractionDigits: 1 }) + ' ms'
</script>

<details class="pipeline">
  <summary>
    <Icon name="right" size={15}/><strong>Pipeline</strong>
    <span>{mode ? '' : 'Full · '}{methods[stats.mode]}</span>
    <span class="timing">{time(stats.elapsed_ms)}</span>
  </summary>
  <ol>
    {#each Object.entries(stages) as [key, label]}
      {@const step = stats[key]}
      <li class:skipped={!!step.reason}>
        <strong>{label}</strong>
        {#if step.reason}
          <small>Skipped · {step.reason}</small>
        {:else}
          <progress aria-label={label + ' share of search time'} max={stats.elapsed_ms || 1} value={step.elapsed_ms}></progress>
          <small>{time(step.elapsed_ms)} · {count(step.count, key === 'files' ? 'file' : 'chunk')}</small>
        {/if}
      </li>
    {/each}
  </ol>
  <p>{#if stats.embedding_model}Model · {stats.embedding_model}. {/if}Core time excludes queue and network. Rank files counts this page.</p>
</details>
