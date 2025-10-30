import { useCallback, useEffect, useMemo, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import './App.css'

type VersionState = {
  current: string | null
  versions: string[]
}

type SwitchReport = {
  state: VersionState
}

const STRINGS = {
  placeholder: '选择一个版本',
  unknownError: '未知错误',
  title: '版本切换工具',
  subtitle: '快速在 vswitch.exe 同级 versions 目录中切换不同的功能版本。',
  refresh: '刷新',
  currentLabel: '当前版本',
  notSet: '未设置',
  targetLabel: '目标版本',
  processing: '处理中…',
  switchPrefix: '切换为 ',
  errorNoSelection: '请先选择要切换的版本',
  infoNoVersions:
    '还没有可用的版本目录，请在 vswitch.exe 所在目录创建 versions/<version-name> 后刷新。',
  success: '已完成版本切换',
  footer:
    '默认会在 vswitch.exe 同级目录寻找 versions 文件夹，并在其中维护 state.json 配置。',
} as const

const toMessage = (error: unknown) => {
  if (error instanceof Error) {
    return error.message
  }
  if (typeof error === 'string') {
    return error
  }
  try {
    return JSON.stringify(error)
  } catch {
    return STRINGS.unknownError
  }
}

function App() {
  const [state, setState] = useState<VersionState | null>(null)
  const [selection, setSelection] = useState('')
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [success, setSuccess] = useState(false)

  const refresh = useCallback(async () => {
    setLoading(true)
    setError(null)
    setSuccess(false)
    try {
      const result = await invoke<VersionState>('get_version_state')
      setState(result)
      setSelection(result.current ?? '')
    } catch (err) {
      setError(toMessage(err))
    } finally {
      setLoading(false)
    }
  }, [])

  useEffect(() => {
    void refresh()
  }, [refresh])

  const selectableVersions = useMemo(() => {
    if (!state) {
      return []
    }
    return state.versions
  }, [state])

  const canSwitch =
    !!selection &&
    (!state?.current || selection !== state.current) &&
    !loading

  const handleSwitch = async () => {
    if (!selection) {
      setError(STRINGS.errorNoSelection)
      return
    }
    setLoading(true)
    setError(null)
    setSuccess(false)
    try {
      const result = await invoke<SwitchReport>('switch_version', {
        target: selection,
      })
      setState(result.state)
      setSelection(result.state.current ?? '')
      setSuccess(true)
    } catch (err) {
      setError(toMessage(err))
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="app-container">
      <header className="app-header">
        <div>
          <h1>{STRINGS.title}</h1>
          <p>{STRINGS.subtitle}</p>
        </div>
        <button className="ghost-button" onClick={refresh} disabled={loading}>
          {STRINGS.refresh}
        </button>
      </header>

      <main className="card">
        <section className="status-row">
          <span className="label">{STRINGS.currentLabel}</span>
          <span className={state?.current ? 'value' : 'value placeholder'}>
            {state?.current ?? STRINGS.notSet}
          </span>
        </section>

        <section className="field">
          <label htmlFor="version-select">{STRINGS.targetLabel}</label>
          <select
            id="version-select"
            value={selection}
            onChange={(event) => {
              setSelection(event.target.value)
              setSuccess(false)
              setError(null)
            }}
            disabled={loading || selectableVersions.length === 0}
          >
            <option value="" disabled>
              {STRINGS.placeholder}
            </option>
            {selectableVersions.map((version) => (
              <option key={version} value={version}>
                {version}
              </option>
            ))}
          </select>
        </section>

        <button
          className="primary-button"
          onClick={handleSwitch}
          disabled={!canSwitch}
        >
          {loading
            ? STRINGS.processing
            : `${STRINGS.switchPrefix}${selection || STRINGS.placeholder}`}
        </button>

        {error && <div className="alert error">{error}</div>}

        {!error && success && (
          <div className="alert success">{STRINGS.success}</div>
        )}

        {selectableVersions.length === 0 && !error && !success && (
          <div className="alert info">{STRINGS.infoNoVersions}</div>
        )}
      </main>

      <footer className="hint">{STRINGS.footer}</footer>
    </div>
  )
}

export default App
