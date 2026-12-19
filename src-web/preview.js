import { parse } from 'acorn'
import { fetchReader } from './api.js'

// Never navigate to the attachment or interpret markup as a document.
export async function original(url, signal) {
  const response = await fetchReader(url, { signal, cache: 'no-store' })
  const reader = response.body.getReader()
  const chunks = []
  let size = 0
  while (true) {
    const { value, done } = await reader.read()
    if (done) break
    size += value.length
    if (size > 8 * 1024 * 1024) {
      await reader.cancel()
      throw new Error('Preview limited to 8 MiB. Download the original to open it.')
    }
    chunks.push(value)
  }
  const bytes = new Uint8Array(await new Blob(chunks).arrayBuffer())
  const prefix = String.fromCharCode(...bytes.slice(0, 12))
  const type = prefix.startsWith('\x89PNG\r\n\x1a\n') ? 'image/png'
    : prefix.startsWith('\xff\xd8\xff') ? 'image/jpeg'
    : /^GIF8[79]a/.test(prefix) ? 'image/gif'
    : /^RIFF....WEBP/s.test(prefix) ? 'image/webp' : null
  if (type) return { image: new Blob([bytes], { type }) }
  if (!prefix.startsWith('%PDF-') && !bytes.includes(0)) {
    try {
      return { text: new TextDecoder('utf-8', { fatal: true, ignoreBOM: true }).decode(bytes) }
    } catch (error) {
      if (!(error instanceof TypeError)) throw error
    }
  }
  throw new Error('No inline preview for this format. Download the original to open it.')
}

const maxCode = 100000

export function language(path) {
  const ext = path.split('.').at(-1).toLowerCase()
  if (['js', 'mjs', 'json', 'csv', 'tsv'].includes(ext)) return ext
  if (['yaml', 'yml', 'toml', 'ini', 'env', 'py', 'sh', 'bash', 'rb'].includes(ext)) return 'hash'
  if (['jsx', 'ts', 'tsx', 'rs', 'go', 'java', 'c', 'h', 'cpp', 'cs', 'jsonc'].includes(ext)) return 'slash'
  if (['html', 'xml', 'svg', 'css'].includes(ext)) return 'source'
}

// Parse only. Never evaluate a document or inject markup.
export function diagnostic(text, lang) {
  if (!text || text.length > maxCode) return
  try {
    if (lang === 'json') JSON.parse(text)
    if (lang === 'js' || lang === 'mjs') {
      try {
        parse(text, { ecmaVersion: 'latest', sourceType: 'module' })
      } catch (error) {
        if (lang === 'mjs') throw error
        parse(text, { ecmaVersion: 'latest', sourceType: 'script' })
      }
    }
  } catch (error) {
    if (error instanceof SyntaxError) {
      const location = error.loc ? ' · Line ' + error.loc.line + ', column ' + (error.loc.column + 1) : ''
      return (lang === 'json' ? 'Invalid JSON' : 'JavaScript syntax') + location + ' · ' + error.message.replace(/ \(\d+:\d+\)$/, '')
    }
    return 'Syntax check unavailable for this file.'
  }
}

// Only display unambiguous, bounded rows. Quoted or irregular input stays verbatim.
export function table(text, lang) {
  if (!['csv', 'tsv'].includes(lang) || text.length > maxCode || text.includes('"')) return
  const lines = text.replace(/\r?\n$/, '').split(/\r?\n/)
  if (lines.length < 2 || lines.length > 500) return
  const rows = lines.map(line => line.split(lang === 'csv' ? ',' : '\t'))
  const width = rows[0].length
  if (width > 1 && width <= 32 && width * rows.length <= 3000 && rows.every(row => row.length === width)) return rows
}

// Return plain strings only. Svelte escapes every segment, including comments and strings.
export function tokens(text, lang) {
  if (!lang || ['source', 'csv', 'tsv'].includes(lang) || text.length > maxCode) return [{ text }]
  const comment = lang === 'hash' ? /#[^\n]*/ : /\/\/[^\n]*/
  const pattern = new RegExp(comment.source + '|' + /"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'|\b(?:let|const|var|async|await|use|fn|def|class|pub|mut|if|else|for|in|while|return|import|from|export|function|true|false|null|None|True|False)\b|\b\d+(?:\.\d+)?\b|\b\w+(?=\s*[:=])/.source, 'g')
  const result = []
  let end = 0
  for (const match of text.matchAll(pattern)) {
    const word = match[0]
    if (result.length > 6000) return [{ text }]
    if (match.index > end) result.push({ text: text.slice(end, match.index) })
    end = match.index + word.length
    const kind = /^[#/]/.test(word) ? 'comment' : /^\d/.test(word) ? 'number'
      : /\s*[:=]/y.test(text.slice(end, end + 32)) ? 'key'
      : /^['"]/.test(word) ? 'string' : 'keyword'
    result.push({ text: word, kind })
  }
  if (end < text.length) result.push({ text: text.slice(end) })
  return result
}

// Keep strings and comments intact when an indexed excerpt cuts across a token.
export function sections(text, lang, start, length, query) {
  const parts = tokens(text, lang)
  if (start < 0) return [parts, [], []]
  const groups = [[], [], []]
  let offset = 0
  for (const part of parts) {
    const end = offset + part.text.length
    for (const [i, edge] of [start, start + length, end].entries()) {
      const next = Math.min(end, edge)
      if (next > offset) {
        groups[i].push({ text: text.slice(offset, next), kind: part.kind })
        offset = next
      }
    }
  }
  if (query && query.length <= length) {
    const literal = query.replace(/[.*+?^$(){}|[\]\\]/g, '\\$&')
    const matches = [...text.slice(start, start + length).matchAll(new RegExp(literal, 'giu'))]
    let position = 0
    groups[1] = groups[1].flatMap(({ kind, text }) => {
      const pieces = []
      const end = position + text.length
      let at = position
      for (const { index } of matches) {
        const stop = Math.min(end, index + query.length)
        if (stop <= at || index >= end) continue
        if (index > at) pieces.push({ kind, text: text.slice(at - position, index - position) })
        pieces.push({ kind, matched: true, text: text.slice(Math.max(index - position, 0), stop - position) })
        at = stop
      }
      if (at < end) pieces.push({ kind, text: text.slice(at - position) })
      position = end
      return pieces
    })
  }
  return groups
}
