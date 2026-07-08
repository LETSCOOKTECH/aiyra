import React from 'react';
import './StatusBar.css';
import { useRuntimeStore } from '../../stores/runtimeStore';
import { useWorkspaceStore } from '../../stores/workspaceStore';

export const StatusBar: React.FC = () => {
  const runtime = useRuntimeStore();
  const activeWorkspaceId = useWorkspaceStore(state => state.activeWorkspaceId);

  return (
    <footer className="aiyra-status-bar">
      <div className="status-item">
        Workspace: <strong>{activeWorkspaceId || 'None'}</strong>
      </div>
      <div className="status-item">
        SQLite: <span className={`status-indicator ${runtime.sqliteConnected ? 'status-ok' : 'status-error'}`}>
          {runtime.sqliteConnected ? 'Connected' : 'Disconnected'}
        </span>
      </div>
      <div className="status-item">
        Runtime: <span className="status-value">{runtime.status}</span>
      </div>
      <div className="status-item">
        Models: <strong>{runtime.modelsCount}</strong>
      </div>
      <div className="status-item status-right">
        Mode: <strong>Offline</strong>
      </div>
    </footer>
  );
};
