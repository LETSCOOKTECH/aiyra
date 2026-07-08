import React from 'react';
import './Trace.css';
import { useTraceStore } from '../../stores/traceStore';

export const Trace: React.FC = () => {
  const traces = useTraceStore(state => state.traces);

  return (
    <div className="trace-shell">
      <div className="trace-header">
        <h3>System Traces</h3>
      </div>
      <div className="trace-content">
        {traces.length === 0 ? (
          <div className="empty-state">
            <p>No traces yet.</p>
          </div>
        ) : (
          <ul className="trace-list">
            {traces.map((trace) => (
              <li key={trace.id} className={`trace-item level-${trace.level}`}>
                <span className="trace-time">{trace.timestamp}</span>
                <span className="trace-message">{trace.message}</span>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
};
