import { useState } from 'react'
import './App.css'

function App() {
  const [file, setFile] = useState(null)
  const [result, setResult] = useState(null)
  const [message, setMessage] = useState('')
  const [loading, setLoading] = useState(false)

  const uploadCSV = async () => {
    if (!file) {
      setMessage('Please select a CSV file.')
      return
    }

    const formData = new FormData()
    formData.append('file', file)

    try {
      setLoading(true)

      const response = await fetch('/api/upload', {
        method: 'POST',
        body: formData,
      })

      const data = await response.json()

      if (!response.ok) throw new Error(data.message || data.error)

      setMessage(data.message)
    } catch (error) {
      setMessage(error.message)
    } finally {
      setLoading(false)
    }
  }

  const analyzeCSV = async () => {
    try {
      setLoading(true)

      const response = await fetch('/api/analyze', {
        method: 'POST',
      })

      const data = await response.json()

      if (!response.ok) throw new Error(data.message || data.error)

      setResult(data)
      setMessage('Analysis completed successfully!')
    } catch (error) {
      setMessage(error.message)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="app">
      <header>
        <h1>CSV Data Quality Analyzer</h1>
        <p>Upload and analyze your CSV files</p>
      </header>

      <main>
        <section className="card">
          <h2>Upload CSV File</h2>

          <input
            type="file"
            accept=".csv"
            onChange={(e) => {
              setFile(e.target.files[0])
              setResult(null)
            }}
          />

          {file && <p>Selected: {file.name}</p>}

          <button onClick={uploadCSV} disabled={loading || !file}>
            Upload CSV
          </button>
        </section>

        <section className="card">
          <h2>Data Analysis</h2>

          <button onClick={analyzeCSV} disabled={loading}>
            Analyze CSV
          </button>
        </section>

        {message && <p className="message">{message}</p>}

        {loading && <p>Processing...</p>}

        {result && (
          <section className="card">
            <h2>Analysis Results</h2>

            <div className="stats">
              <div>
                <span>Total Rows</span>
                <strong>{result.total_rows}</strong>
              </div>

              <div>
                <span>Total Columns</span>
                <strong>{result.total_columns}</strong>
              </div>

              <div>
                <span>Duplicate Rows</span>
                <strong>{result.duplicate_rows}</strong>
              </div>

              <div>
                <span>Unique Rows</span>
                <strong>{result.unique_rows}</strong>
              </div>
            </div>

            <h3>Columns</h3>
            <ul>
              {result.columns?.map((column, index) => (
                <li key={index}>{column}</li>
              ))}
            </ul>

            <h3>JSON Response</h3>
            <pre>{JSON.stringify(result, null, 2)}</pre>
          </section>
        )}
      </main>
    </div>
  )
}

export default App