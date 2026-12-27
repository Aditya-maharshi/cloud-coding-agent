import type { Run } from './types/api';

const EMPTY_RUNS: readonly Run[] = [];

export function App() {
  return (
    <main
      style={{
        fontFamily: 'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif',
        maxWidth: '960px',
        margin: '0 auto',
        padding: '2rem 1.5rem',
        color: '#111827',
      }}
    >
      <header style={{ marginBottom: '2rem', borderBottom: '1px solid #e5e7eb', paddingBottom: '1rem' }}>
        <h1 style={{ margin: 0, fontSize: '1.5rem' }}>Cloud Coding Agent</h1>
        <p style={{ margin: '0.5rem 0 0', color: '#4b5563' }}>
          Durable execution control plane
        </p>
      </header>

      <section aria-label="Runs">
        <h2 style={{ fontSize: '1.125rem', marginBottom: '0.75rem' }}>Runs</h2>
        {EMPTY_RUNS.length === 0 ? (
          <p style={{ color: '#6b7280' }}>No runs yet.</p>
        ) : (
          <ul>
            {EMPTY_RUNS.map((run) => (
              <li key={run.id}>
                {run.id} — {run.status} — {run.task}
              </li>
            ))}
          </ul>
        )}
      </section>
    </main>
  );
}
