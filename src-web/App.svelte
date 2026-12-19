<script>
  import { onMount, tick } from 'svelte'
  import { SvelteSet } from 'svelte/reactivity'
  import Branch from './Branch.svelte'
  import logo from '../assets/icon-gradient.svg?no-inline'
  import { directories, indexedFiles, request } from './api.js'
  import Icon from './Icon.svelte'
  import Pipeline from './Pipeline.svelte'
  import Match from './Match.svelte'
  import Reader from './Reader.svelte'

  let { name, snapshot, embeddings, originals, signedIn, readerContext } = $props()
  const pageSize = 30
  const count = (n, noun) => n.toLocaleString() + ' ' + noun + (n === 1 ? '' : 's')
  let spaces = $state([])
  let scope = $state('')
  let selected = $derived(spaces.find(s => s.name === scope))
  let canBrowse = $derived(originals.includes(scope))
  let draft = $state('')
  let query = $state('')
  let mode = $state('')
  let searchScope = $state('')
  let lastResults = $state(null)
  let previousFolder
  let readerRow = $state(-1)
  let readerTrigger
  const mobile = window.matchMedia('(max-width: 760px)')
  let narrow = $state(mobile.matches)
  let sidebar = $state(!mobile.matches)
  let menu, library
  const expanded = new SvelteSet()
  const treeRequest = new AbortController()
  let liveDirectory = $state.raw(null)
  let indexedDirectory = $state.raw(null)
  let refreshLive = true
  let folderLimit = $state(100)

  function directory(space, path) {
    return originals.includes(space.name) ? liveDirectory(space, path) : indexedDirectory(space, path)
  }
  let folders = $state(false)
  let live = $derived(folders && canBrowse)
  let folder = $state('')
  let offset = $state(0)
  let rows = $state.raw([])
  let stats = $state(null)
  let file = $state(null)
  let ready = $state(false)
  let health = $state('Connecting')
  let warning = $state('')
  let availability = $state(null)
  let loading = $state(false)
  let shown = $state(false)
  let refreshError = $state('')
  let error = $state('')
  let progress = $state(null)
  let locked = $state(false)
  let input, heading, pending, retry, polling, catalogRequest
  let version, refreshDue = false

  function begin(keep) {
    pending?.abort()
    pending = new AbortController()
    error = ''
    if (!keep) {
      stats = null
      rows = []
      shown = false
      refreshError = ''
    }
    return pending.signal
  }

  function lockReader() {
    pending?.abort()
    catalogRequest?.abort()
    polling?.abort()
    clearTimeout(retry)
    ready = loading = shown = false
    refreshError = ''
    locked = true
    readerTrigger = previousFolder = lastResults = null
    readerRow = -1
    searchScope = mode = ''
    offset = 0
    health = 'Access changed'
    error = 'Your access changed. Reopen the reader to continue.'
    draft = query = folder = scope = warning = ''
    folders = false
    spaces = rows = []
    expanded.clear()
    treeRequest.abort()
    liveDirectory = indexedDirectory = null
    sidebar = false
    availability = file = stats = progress = null
    tick().then(() => heading?.focus())
  }

  async function reloadCatalog() {
    if (locked || catalogRequest) return
    refreshDue = false
    catalogRequest = new AbortController()
    const signal = catalogRequest.signal
    try {
      const catalog = await request('/api/spaces', signal)
      if (signal.aborted) return
      spaces = catalog
      ready = true
      // Ignore intermediate index batches for live reads. A completed
      // revision gets a fresh cache, even if the previous response is late.
      if (refreshLive || !liveDirectory) {
        liveDirectory = directories('/api/live/directory', treeRequest.signal)
        refreshLive = false
      }
      indexedDirectory = directories('/api/index/directory', treeRequest.signal)
      if (scope && !selected) lockReader()
      else if (loading || file) refreshDue = true
      else {
        const last = selected ? Math.max(0, Math.floor((selected.files - 1) / pageSize) * pageSize) : 0
        browse(query ? offset : Math.min(offset, last), false, shown)
      }
    } catch (e) {
      if (!signal.aborted) {
        if (shown) refreshError = e.message
        else error = e.message
        refreshDue = true
      }
    } finally {
      catalogRequest = null
    }
  }

  async function closeReader() {
    file = null
    if (locked) return
    const target = readerTrigger
    readerTrigger = null
    if (refreshDue) await reloadCatalog()
    await tick()
    if (!locked) (target?.isConnected ? target : heading)?.focus({ preventScroll: true })
  }

  async function connect(manual = true) {
    if (locked) return
    clearTimeout(retry)
    polling?.abort()
    polling = new AbortController()
    const signal = polling.signal
    const before = progress
    try {
      const state = await request('/health', signal)
      if (signal.aborted) return
      progress = state.progress
      availability = state
      warning = state.last_error || ''
      health = state.degraded ? 'Degraded' : progress ? 'Indexing' : state.ready ? 'Ready' : 'Starting'
      if (!state.ready) {
        ready = false
        warning ||= 'Opening the index…'
        return
      }
      const current = state.instance_id + '/' + state.revision
      if (manual || (!progress && (before || current !== version))) refreshLive = true
      if (manual || !ready || version !== current || before?.published !== progress?.published ||
          before?.space !== progress?.space || Boolean(before) !== Boolean(progress)) refreshDue = true
      version = current
      if (refreshDue && !file && !loading) reloadCatalog()
    } catch (e) {
      if (!signal.aborted) {
        if (signedIn) return lockReader()
        health = 'Unavailable'
        warning = e.message
        if (!ready) error = e.message
      }
    } finally {
      if (!signal.aborted && !locked) retry = setTimeout(() => connect(false), progress || !ready ? 400 : 2500)
    }
  }

  onMount(() => {
    const resize = () => { narrow = mobile.matches; sidebar = !narrow }
    const shortcut = e => {
      if (file || locked) return
      if (e.key === 'Escape' && narrow && sidebar) toggleMenu()
      if ((e.ctrlKey || e.metaKey) && e.key === 'k') {
        e.preventDefault()
        if (narrow) sidebar = false
        input.focus()
        input.select()
      }
    }
    window.addEventListener('keydown', shortcut)
    const restore = e => { if (e.persisted && signedIn !== undefined) location.reload() }
    const hide = () => { if (signedIn) lockReader() }
    const check = () => { if (signedIn !== undefined) connect(false) }
    mobile.addEventListener('change', resize)
    window.addEventListener('accesschanged', lockReader)
    window.addEventListener('pagehide', hide)
    window.addEventListener('pageshow', restore)
    window.addEventListener('focus', check)
    connect()
    return () => {
      clearTimeout(retry)
      pending?.abort()
      polling?.abort()
      catalogRequest?.abort()
      treeRequest.abort()
      window.removeEventListener('keydown', shortcut)
      mobile.removeEventListener('change', resize)
      window.removeEventListener('accesschanged', lockReader)
      window.removeEventListener('pagehide', hide)
      window.removeEventListener('pageshow', restore)
      window.removeEventListener('focus', check)
    }
  })

  async function browse(start = 0, focus = false, keep = false, scroll) {
    const active = document.activeElement
    const focusedRow = active?.closest('.rows')
    const signal = begin(keep)
    loading = true
    if (focus) {
      await tick()
      if (signal.aborted) return
      heading.focus({ preventScroll: true })
      window.scrollTo(0, 0)
    }
    try {
      let result
      if (folders) {
        let path = ''
        result = await directory(selected, path)
        for (const part of folder.split('/').filter(Boolean)) {
          if (signal.aborted) return
          const next = path ? path + '/' + part : part
          if (!result.some(row => row.is_dir && row.path === next)) break
          path = next
          result = await directory(selected, path)
        }
        if (!signal.aborted) folder = path
      } else if (query) {
        const response = await request('/api/index/search', signal, {
          query, options: { space: scope || null, mode: mode || undefined, offset: start, limit: pageSize },
        })
        if (signal.aborted) return
        stats = response.stats
        result = response.hits ?? response
        if (!result.length && start && stats) {
          const last = Math.max(0, Math.floor((stats.ranked_files - 1) / pageSize) * pageSize)
          if (last < start) return browse(last, focus, keep, scroll)
        }
      } else if (scope) {
        result = await indexedFiles(scope, start, pageSize, signal)
      } else {
        result = spaces
      }
      if (!signal.aborted) {
        offset = start
        rows = result
        shown = true
        refreshError = ''
        await tick()
        if (signal.aborted) return
        if (scroll !== undefined) window.scrollTo(0, scroll)
        if (keep && focusedRow && !active.isConnected && !file) heading.focus({ preventScroll: true })
      }
    } catch (e) {
      if (!signal.aborted) {
        if (keep) refreshError = e.message
        else error = e.message
      }
    } finally {
      if (!signal.aborted) loading = false
    }
  }

  function search(event) {
    event.preventDefault()
    const next = draft.trim()
    if (!next) return clear()
    if (!query) previousFolder = { scope, folders, folder, folderLimit, offset, scroll: window.scrollY }
    query = next
    scope = searchScope
    folders = false
    lastResults = null
    browse(0, true)
  }

  function choose(space) {
    searchScope = space
    if (query) {
      scope = space
      browse(0, true)
    }
  }

  function back() {
    previousFolder = { scope, folders, folder, folderLimit, offset, scroll: window.scrollY }
    const saved = lastResults
    lastResults = null
    query = saved.query
    draft = saved.draft
    scope = searchScope = saved.scope
    mode = saved.mode
    folders = false
    browse(saved.offset, true, false, saved.scroll)
  }

  function navigate(space, showFolders, path = '') {
    if (mobile.matches) sidebar = false
    if (!query && scope === space && folders === showFolders && path === folder) return
    if (query) {
      lastResults = { query, draft, scope, mode, offset, scroll: window.scrollY }
      previousFolder = null
      query = draft = ''
    }
    scope = searchScope = space
    folderLimit = 100
    folders = showFolders
    folder = path
    if (showFolders) {
      expanded.add(JSON.stringify([space, '']))
      if (path) expanded.add(JSON.stringify([space, path]))
    }
    browse(0, true)
  }

  async function toggleMenu() {
    sidebar = !sidebar
    if (!narrow) return
    await tick()
    if (sidebar) library.querySelector('button').focus()
    else menu.focus()
  }

  function trapDrawer(e) {
    if (e.key !== 'Tab' || !sidebar || !narrow || file) return
    const items = library.querySelectorAll('button, a')
    const first = items[0], last = items[items.length - 1]
    if (e.shiftKey && e.target === first || !e.shiftKey && e.target === last) {
      e.preventDefault()
      const next = e.shiftKey ? last : first
      next.focus()
    }
  }

  function toggle(space, path = '') {
    const key = JSON.stringify([space, path])
    if (expanded.has(key)) expanded.delete(key)
    else expanded.add(key)
  }

  function freezeRows() {
    if (!loading) return
    pending.abort()
    loading = false
    refreshDue = true
  }

  function open(space, row) {
    freezeRows()
    readerRow = -1
    readerTrigger = document.activeElement
    file = { ...row, space, live: originals.includes(space) }
  }

  function view(i, trigger) {
    freezeRows()
    readerRow = i
    readerTrigger = trigger ?? document.querySelectorAll('.rows > li > button.hit')[i]
    file = folders ? { ...rows[i], space: scope, live } : rows[i]
  }

  function clear() {
    draft = ''
    if (query) {
      query = ''
      const saved = previousFolder
      previousFolder = null
      scope = searchScope = saved.scope
      folders = saved.folders
      folder = saved.folder
      folderLimit = saved.folderLimit
      browse(saved.offset, false, false, saved.scroll)
    }
    input.focus()
  }
</script>

<svelte:window onkeydown={trapDrawer}/>
<header inert={narrow && sidebar}>
  <button bind:this={menu} class="icon" aria-label="Toggle sidebar" aria-expanded={sidebar} aria-controls="library" onclick={toggleMenu}><Icon name="panel" size={20}/></button>
  <button class="brand" aria-label={name + ' home'} onclick={() => navigate('', false)}>
    <img src={logo} width="30" height="30" alt=""/><span>{name}</span>
  </button>
  <form role="search" onsubmit={search}>
    <fieldset disabled={!ready}>
      <div class="query">
        <Icon name="search" size={19}/>
        <input type="search" bind:this={input} value={draft}
          oninput={e => { draft = e.target.value; if (!draft && query) clear() }}
          placeholder={narrow ? 'Search' : 'Search indexed text and paths'} aria-keyshortcuts="Control+k Meta+k" aria-label="Search indexed text and paths" />
        {#if !draft && !narrow}<kbd>Ctrl K</kbd>{/if}
        {#if draft}<button class="icon" type="button" aria-label="Clear search" onclick={clear}><Icon name="close"/></button>{/if}
      </div>
      <select class="scope" aria-label="Search scope" value={searchScope} onchange={e => choose(e.target.value)}>
        <option value="">All Spaces</option>
        {#each spaces as space}<option value={space.name}>{space.name}</option>{/each}
      </select>
      <select aria-label="Search method" title="Search method" value={mode}
        onchange={e => { mode = e.target.value; if (query) browse(0, true) }}>
        <option value="">Full</option>
        <option value="keyword">Lexical</option>
        <option value="similarity" disabled={!embeddings}>{embeddings ? 'Semantic' : 'Semantic · no model'}</option>
      </select>
      <button class="primary" aria-label="Search"><Icon name="search"/><span>Search</span></button>
    </fieldset>
  </form>
  {#if !narrow}{@render status()}{/if}
</header>

{#snippet status()}
  <span class="badge">{snapshot ? 'Snapshot' : 'Live service'}</span>
  <span class="health" class:ok={health === 'Ready'} role="status">{health}</span>
  <button class="icon" aria-label="Refresh overview" title="Refresh overview" onclick={connect}><Icon name="refresh" /></button>
{/snippet}


<div class="layout">
  {#if narrow && sidebar}
    <button class="scrim" tabindex="-1" aria-label="Dismiss navigation" onclick={toggleMenu}></button>
  {/if}
  <aside bind:this={library} aria-label="Explorer" id="library" hidden={!sidebar}>
    <nav aria-label="Space folders">
      <div class="nav-title"><p class="eyebrow">Explorer</p>
        {#if narrow}<button class="icon" aria-label="Close explorer" onclick={toggleMenu}><Icon name="close"/></button>{/if}
      </div>
      <button class="space" aria-current={!scope && !query ? 'page' : undefined} onclick={() => navigate('', false)}>
        <Icon name="stack"/>Library
      </button>
      <p class="eyebrow">Spaces</p>
      {#each spaces as space (space.name)}
        {@const shown = expanded.has(JSON.stringify([space.name, '']))}
        {@const active = scope === space.name}
        <div class="space-row" class:chosen={active && !query && folders && !folder}>
          <button class="expand" aria-label={'Toggle folders for ' + space.name}
            aria-expanded={shown} onclick={() => toggle(space.name)}><Icon name="right" size={16}/></button>
          <button class="space" title={space.name} aria-current={active && !query && folders && !folder ? 'page' : undefined} onclick={() => navigate(space.name, true)}>
            <span>{space.name}</span><small>{space.files.toLocaleString()}</small>
          </button>
        </div>
        {#if shown}
          <Branch {space} path="" {directory} {expanded} {toggle} current={active && folders ? folder : null} visit={navigate} {open}/>
        {/if}
      {/each}
      {#if !locked && signedIn === false}
        <a class="space" href="/auth/login">Sign in</a>
      {:else if !locked && signedIn}
        <button class="space" onclick={async () => {
          const response = await fetch('/auth/logout', {method: 'POST', redirect: 'manual', headers: { 'X-Reader-Context': readerContext }})
          if (response.type === 'opaqueredirect') location.replace('/web')
          else if ([401, 409].includes(response.status)) lockReader()
          else warning = 'Sign out failed. Try again.'
        }}>Sign out</button>
      {/if}
    </nav>
  </aside>
  <main inert={sidebar && narrow}>
  {#if narrow}<div class="mobile-state">{@render status()}</div>{/if}
  {#if progress}
    <div class="activity">
      <strong role="status">{progress.phase === 'preparing' ? 'Preparing index' : progress.phase === 'publishing' ? 'Saving index' : progress.phase === 'discovering' ? 'Discovering files' : 'Indexing'}{progress.space ? ' · ' + progress.space : ''}</strong>
      <span>{progress.phase === 'preparing' ? progress.processed + ' files prepared' : progress.visited + ' visited · ' + progress.processed + ' checked'}</span>
      {#if progress.embedded}<span>{count(progress.embedded, "chunk")} embedded</span>{/if}
      {#if progress.published}<span>{progress.published} newly published</span>{/if}
    </div>
  {/if}
  {#if availability?.skipped || availability?.stale || availability?.failed}
    <details class="availability">
      <summary>{[availability.skipped && availability.skipped + ' name only', availability.stale && availability.stale + ' stale', availability.failed && availability.failed + ' failed'].filter(Boolean).join(' · ')}</summary>
      {#if availability.skipped}Search by name or path. {Object.entries(availability.skip_reasons).map(([reason, n]) => n + ' ' + reason).join(' · ')}.{/if}
      {#if availability.stale}Stale files show the last successful extraction.{/if}
      {#if availability.failed}Extraction failed. Check the service log.{/if}
    </details>
  {/if}
  {#if refreshError}<p role="alert" class="notice">Showing the previous view. {refreshError} <button onclick={connect}>Retry</button></p>{/if}
  {#if warning}
    <details class="notice" open><summary>{health} · Service details</summary>{warning}</details>
  {/if}
  <div class="section-head">
    <div>
      <h1 tabindex="-1" bind:this={heading}>{query ? 'Results for “' + query + '”' : scope || 'Library'}</h1>
    </div>
    <div class="controls">
      {#if lastResults}<button class="back" onclick={back}>Back to results</button>{/if}
      {#if selected && !query}
        <div class="switch" role="group" aria-label="File source">
          <button aria-pressed={!folders} onclick={() => folders && navigate(scope, false)}><Icon name="stack" />Indexed files</button>
          <button aria-pressed={folders} onclick={() => !folders && navigate(scope, true)}><Icon name="folder" />Folders</button>
        </div>
      {/if}
    </div>
  </div>
  {#if folders && folder}
    <nav class="crumbs" aria-label="Current directory">
      <button onclick={() => navigate(scope, true)}>Root</button>
      {#if folder}
        {#each folder.split('/') as part, i}
          <Icon name="right" size={14} />
          <button onclick={() => navigate(scope, true, folder.split('/').slice(0, i + 1).join('/'))}>{part}</button>
        {/each}
      {/if}
    </nav>
  {/if}
  <p role="status" class="summary">
    {#if !ready || (loading && !shown)}{error ? '' : 'Loading…'}
    {:else if error}{''}
    {:else if query}{rows.length ? (offset + 1) + '–' + (offset + rows.length) + ' of ' : ''}{count(stats?.ranked_files ?? rows.length, 'ranked file')}{stats?.mode === 'hybrid' ? ' · Hybrid candidates' : ''}
    {:else if folders}{live ? 'Live originals' : 'Indexed paths'} · {count(rows.length, 'item')}
    {:else if selected}{count(selected.files, 'indexed file')} · {count(selected.chunks, 'chunk')}
    {:else}{count(spaces.length, 'Space')} · {count(spaces.reduce((n,s) => n + s.files, 0), 'indexed file')}
    {/if}
    {#if shown && loading} · Updating…{/if}
  </p>
  {#if stats}<Pipeline {stats} {mode}/>{/if}
  {#if error}
    <div class="empty" role="alert">{error}{#if locked}<a href="/web">Reopen reader</a>{:else}<button onclick={connect}>Try again</button>{/if}</div>
  {:else if ready && shown}
    {#if !rows.length}
      <div class="empty">
        <Icon name={query ? 'search' : 'folder'} size={28} />
        {#if progress && !live}Indexing is in progress. No saved results yet.
        {:else if warning && !live}No saved results. Check service details above.
        {:else if query}No matches. Try another term or Space.
        {:else if folders}This directory is empty.
        {:else if scope}No indexed files on this page.
        {:else}No Spaces configured.{/if}
      </div>
    {:else if !scope && !query}
      <div class="cards">
        <div class="columns"><span>Space</span><span>Browse</span><span>Indexed files</span></div>
        {#each rows as space}
          <button class="card" onclick={() => { navigate(space.name, true) }}>
            <span class="space-name"><span class="tile"><Icon name="stack" size={18}/></span><strong>{space.name}</strong></span>
            <span class="source-label" class:available={originals.includes(space.name)}>{originals.includes(space.name) ? 'Live folders' : 'Indexed folders'}</span>
            <span>{space.files.toLocaleString()}<span class="mobile-unit">{space.files === 1 ? ' indexed file' : ' indexed files'}</span></span>
            <Icon name="right"/>
          </button>
        {/each}
      </div>
    {:else}
      <ul class="rows">
        {#each folders ? rows.slice(0, folderLimit) : rows as row, i (JSON.stringify([row.space ?? scope, row.path, row.is_dir]))}
          <li class:archive={folders && row.archive}>
            {#if folders}
              {@const leaf = row.path.split('/').at(-1)}
              {#if row.is_dir}
                <button class="directory" onclick={() => navigate(scope, true, row.path)}><Icon name="folder" size={21}/><strong>{leaf}</strong><Icon name="right" /></button>
                {#if row.archive}<button class="archive-file" aria-label={'Open archive file ' + leaf} onclick={() => open(scope, row)}>ZIP file</button>{/if}
              {:else}
                <button onclick={event => view(i, event.currentTarget)}>
                  <Icon name="file" size={21}/><strong>{leaf}</strong><Icon name="right"/>
                </button>
              {/if}
            {:else}
              <button class:hit={!!query} onclick={event => view(i, event.currentTarget)}>
                <Icon name="file" size={21}/>
                <span class="detail">
                  <strong><Match text={row.path.split('/').at(-1)} {query}/></strong>
                  {#if row.path.includes('/')}<span class="location">{row.path.slice(0, row.path.lastIndexOf('/'))}</span>{/if}
                  <small>{#if row.status}{row.space} · {row.status === 'archive' ? 'ZIP archive' : row.status === 'stale' ? 'Stale · last saved text' : row.status === 'name only' ? 'Name/path only' : 'Name/path only · ' + row.status}{:else}{query ? row.space + ' · Chunk ' + (row.ordinal + 1) + ' · Score ' + row.score.toFixed(3) : count(row.bytes, 'byte') + ' · ' + count(row.chunks, 'chunk')}{/if}</small>
                  {#if row.preview}<span class="preview"><Match text={row.preview} {query}/></span>{/if}
                </span>
                <Icon name="right" />
              </button>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
    {#if folders && folderLimit < rows.length}
      <div class="pages"><button onclick={() => folderLimit += 100}>Show more ({rows.length - folderLimit})</button></div>
    {/if}
    {#if !folders && (query ? offset || stats?.has_more : selected && (offset || rows.length < selected.files))}
      <nav class="pages" aria-label="File pages">
        <button disabled={!offset} onclick={() => browse(offset - pageSize, true)}>Previous</button>
        Page {offset / pageSize + 1}
        <button disabled={query ? !stats?.has_more : rows.length < pageSize || offset + rows.length >= selected.files} onclick={() => browse(offset + pageSize, true)}>Next</button>
      </nav>
    {/if}
  {/if}
  </main>
</div>

{#if file}
  <Reader {file} position={query && readerRow >= 0 ? offset + readerRow + 1 : 0}
    previous={query && readerRow > 0 ? () => view(readerRow - 1) : null}
    next={query && readerRow >= 0 && readerRow + 1 < rows.length ? () => view(readerRow + 1) : null} {query} canDownload={originals.includes(file.space)} close={closeReader} />
{/if}
