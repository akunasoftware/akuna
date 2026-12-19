<script>
  let { text, query } = $props()
  let parts = $derived.by(() => {
    if (!query || query.length > text.length) return [text]
    const literal = query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    return text.split(new RegExp('(' + literal + ')', 'iu'))
  })
</script>

{#each parts as part, i}{#if i % 2}<mark>{part}</mark>{:else}{part}{/if}{/each}
