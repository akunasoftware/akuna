<script>
  import { onMount, tick } from 'svelte'
  import { fetchReader, fileUrl, request } from './api.js'
  import { original, language, diagnostic, sections, table } from './preview.js'
  import Icon from './Icon.svelte'

  let { file, canDownload, close, query, previous, next, position } = $props()
  const url = $derived(fileUrl('/api/live/file', file))
  let archive = $derived(/\.zip$/i.test(file.path))
  let checkAccess = $derived(archive || /\.zip\//i.test(file.path))
  let allowed = $state('')
  let denied = $state('')
  let downloadable = $derived(canDownload && (!checkAccess || allowed === url))
  let downloadLabel = $derived(archive ? 'Download ZIP' : 'Download original')
  let dialog
  let passage = $state()
  let showOriginal = $state(false)
  let text = $state('')
  let image = $state('')
  let stale = $state(false)
  let message = $state('')
  let copied = $state('')
  let start = $derived.by(() => {
    if (showOriginal || !file.preview || !Number.isSafeInteger(file.preview_start)) return -1
    // Rust reports a UTF-8 byte offset. DOM string positions use UTF-16.
    const bytes = new TextEncoder().encode(text)
    if (file.preview_start > bytes.length) return -1
    const offset = new TextDecoder('utf-8', { ignoreBOM: true }).decode(bytes.subarray(0, file.preview_start)).length
    return text.startsWith(file.preview, offset) ? offset : -1
  })
  let lang = $derived(language(file.path))
  let issue = $derived(diagnostic(text, lang))
  let groups = $derived(sections(text, lang, start, file.preview?.length, query))
  let grid = $derived(showOriginal && table(text, lang))
  let raw = $state(false)

  onMount(() => {
    showOriginal = Boolean(file.live && canDownload && !archive)
    dialog.showModal()
  })

  $effect(() => {
    allowed = denied = ''
    if (!checkAccess || !canDownload) return
    const controller = new AbortController()
    const target = url
    fetchReader(target, { method: 'HEAD', signal: controller.signal, cache: 'no-store' })
      .then(() => { if (!controller.signal.aborted) allowed = target })
      .catch(() => { if (!controller.signal.aborted) denied = target })
    return () => controller.abort()
  })

  $effect(() => {
    const controller = new AbortController()
    const signal = controller.signal
    const live = showOriginal
    let objectUrl
    stale = raw = false
    text = image = copied = ''
    message = live ? 'Loading live original…' : 'Loading indexed text…'
    const load = live ? original(url, signal) : request(fileUrl('/api/index/text', file), signal)
    load.then(async data => {
      if (signal.aborted) return
      message = ''
      if (data.image) {
        image = objectUrl = URL.createObjectURL(data.image)
      } else {
        text = data.text
        stale = data.status === 'stale'
        if (!text) message = live ? 'This file is empty.'
          : data.status === 'archive' ? 'ZIP archive. Open its folder to browse indexed members.'
          : data.status === 'name only' ? 'Name/path only'
          : data.status ? 'Name/path only · ' + data.status
          : 'No extracted text is saved.'
      }
      await tick()
      if (!signal.aborted) passage?.scrollIntoView({ block: 'center' })
    }).catch(error => {
      if (signal.aborted) return
      message = error.status === 404
        ? live ? 'The live original is missing. Check Extracted for saved text.'
          : 'No indexed text for this file. It may still be indexing or unsupported.'
        : (live ? 'Original: ' : 'Extracted: ') + error.message
    })
    return () => {
      controller.abort()
      if (objectUrl) URL.revokeObjectURL(objectUrl)
    }
  })

  async function copy() {
    const value = text
    try {
      await navigator.clipboard.writeText(value)
      if (text === value) copied = 'Copied'
    } catch {
      copied = 'Select text to copy'
    }
  }
</script>

{#snippet code(parts)}
  {#each parts as part}<span class={part.kind}>{#if part.matched}<mark>{part.text}</mark>{:else}{part.text}{/if}</span>{/each}
{/snippet}

<dialog bind:this={dialog} onclose={close} aria-labelledby="file-title">
  <div class="reader-head">
    <div>
      <span class="eyebrow">{file.space} · {showOriginal ? 'Live original' : 'Indexed text'}</span>
      <h2 id="file-title">{file.path.split('/').at(-1)}</h2>
      {#if file.path.includes('/')}<span class="location">{file.path.slice(0, file.path.lastIndexOf('/'))}</span>{/if}
    </div>
    {#if position}
      <div class="reader-pager">
        <button class="icon" aria-label="Previous result" disabled={!previous} onclick={previous}><Icon name="right"/></button>
        <span aria-live="polite">{position}</span>
        <button class="icon" aria-label="Next result" disabled={!next} onclick={next}><Icon name="right"/></button>
      </div>
    {/if}
    <button class="icon" aria-label="Close reader" onclick={() => dialog.close()}><Icon name="close" size={22} /></button>
  </div>
  <div class="reader-tools">
    <div class="switch" role="group" aria-label="File view">
      <button aria-pressed={!showOriginal} onclick={() => showOriginal = false}>Extracted</button>
      {#if downloadable && !archive}<button aria-pressed={showOriginal} onclick={() => showOriginal = true}>Original</button>{/if}
    </div>
    {#if grid}<button class="copy" onclick={() => raw = !raw}>{raw ? 'Table' : 'Source'}</button>{/if}
    {#if text}<button class="copy" onclick={copy}><Icon name="copy" size={16}/>{copied || 'Copy'}</button>{/if}
    {#if downloadable}
      <a class="download" aria-label={downloadLabel} title={downloadLabel} href={url} download={file.path.split('/').at(-1)}>
        <Icon name="download" size={16}/><span>{downloadLabel}</span>
      </a>
    {/if}
  </div>
  {#if archive && denied === url}<p class="notice" role="status">ZIP download unavailable. Browse permitted files inside the folder.</p>{/if}
  {#if stale}<p class="notice" role="status">Stale · showing the last successful extraction.</p>{/if}
  {#if issue}<p class="notice" role="status">{issue}</p>{/if}
  {#key JSON.stringify([file.space, file.path, showOriginal])}
    <div class="document">
      {#if message}
        <p role="status">{message}</p>
      {:else if image}
        <img src={image} alt={file.path} onerror={() => message = 'Image preview failed. Download the original to open it.'}/>
      {:else if grid && !raw}
        <table aria-label={file.path}>
          <tbody>{#each grid as cells}<tr>{#each cells as cell}<td>{cell}</td>{/each}</tr>{/each}</tbody>
        </table>
      {:else}
        <pre class:source={!!lang}>{@render code(groups[0])}{#if start >= 0}<span class="passage" bind:this={passage}>{@render code(groups[1])}</span>{@render code(groups[2])}{/if}</pre>
      {/if}
    </div>
  {/key}
</dialog>
