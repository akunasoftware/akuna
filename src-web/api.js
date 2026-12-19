const { readerContext, instance } = JSON.parse(document.getElementById('settings').textContent)

export async function fetchReader(url, options) {
  const headers = new Headers(options.headers)
  headers.set("X-Service-Instance", instance)
  if (readerContext) headers.set('X-Reader-Context', readerContext)
  const response = await fetch(url, { ...options, headers })
  if (response.status === 409 || (readerContext && (response.status === 401 || (url === '/health' && response.status === 403)))) {
    window.dispatchEvent(new Event('accesschanged'))
    throw new Error('Access changed. Reopen the reader.')
  }
  if (!response.ok) {
    const data = await response.json().catch(() => null)
    const error = new Error(data?.error || 'Request failed (' + response.status + ')')
    error.status = response.status
    throw error
  }
  return response
}

export async function request(url, signal, body) {
  const options = { signal, cache: 'no-store' }
  if (body) {
    options.method = 'POST'
    options.headers = { 'Content-Type': 'application/json' }
    options.body = JSON.stringify(body)
  }
  const response = await fetchReader(url, options)
  const data = await response.json()
  const stats = response.headers.get('X-Search-Stats')
  return stats ? { hits: data, stats: JSON.parse(stats) } : data
}

export function fileUrl(route, { space, path }) {
  return route + '?' + new URLSearchParams({ space, path })
}

export function indexedFiles(space, offset, limit, signal) {
  const params = new URLSearchParams({ space, offset, limit })
  return request('/api/index/files?' + params, signal)
}

// Share tree and main-pane requests within one revision. Rejected reads can retry.
export function directories(route, signal) {
  const listings = new Map()
  return (space, path) => {
    const key = JSON.stringify([space.name, path])
    if (!listings.has(key)) {
      const url = fileUrl(route, { space: space.name, path })
      const result = request(url, signal)
        .then(rows => rows.sort((a, b) => Number(b.is_dir) - Number(a.is_dir)))
      listings.set(key, result)
      result.catch(() => listings.delete(key))
    }
    return listings.get(key)
  }
}
