<script>
  import Branch from './Branch.svelte'
  import Icon from './Icon.svelte'

  let { space, path, directory, expanded, toggle, current, visit, open } = $props()
  let limit = $state(100)
</script>

{#await directory(space, path)}
  <small class="tree-note" role="status">Loading…</small>
{:then entries}
  <ul class="branch">
    {#each entries.slice(0, limit) as entry (entry.is_dir + entry.path)}
      {@const name = entry.path.split('/').at(-1)}
      <li>
        {#if entry.is_dir}
          {@const shown = expanded.has(JSON.stringify([space.name, entry.path]))}
          <div class="tree-row" class:chosen={current === entry.path}>
            <button class="expand" aria-label={'Toggle ' + entry.path} aria-expanded={shown}
              onclick={() => toggle(space.name, entry.path)}><Icon name="right" size={14}/></button>
            <button title={entry.path} aria-current={current === entry.path ? 'page' : undefined}
              onclick={() => visit(space.name, true, entry.path)}>
              <Icon name="folder" size={16}/><span>{name}</span>
            </button>
          </div>
          {#if shown}
            <Branch {space} path={entry.path} {directory} {expanded} {toggle} {current} {visit} {open}/>
          {/if}
        {:else}
          <button class="tree-file" title={entry.path} onclick={() => open(space.name, entry)}>
            <Icon name="file" size={15}/><span>{name}</span>
          </button>
        {/if}
      </li>
    {:else}
      <li class="tree-note">Empty folder</li>
    {/each}
    {#if entries.length > limit}
      <li><button class="tree-note" onclick={() => limit += 100}>Show more ({entries.length - limit})</button></li>
    {/if}
  </ul>
{:catch error}
  <small class="tree-note" role="alert">{error.message}</small>
{/await}
