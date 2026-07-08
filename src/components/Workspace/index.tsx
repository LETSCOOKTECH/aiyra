import React from 'react';
import './Workspace.css';
import { useWorkspaceStore } from '../../stores/workspaceStore';

export const Workspace: React.FC = () => {
  const activeWorkspaceId = useWorkspaceStore(state => state.activeWorkspaceId);

  return (
    <div className="workspace-shell">
      <header className="workspace-header">
        <h2>{activeWorkspaceId ? `Workspace: ${activeWorkspaceId}` : 'No Active Workspace'}</h2>
      </header>
      <div className="workspace-content">
        {!activeWorkspaceId ? (
          <div className="empty-state">
            <p>Select or create a workspace to begin.</p>
          </div>
        ) : (
          <div className="empty-state">
            <p>Workspace ready. Content Region.</p>
          </div>
        )}
      </div>
      <footer className="workspace-footer">
        <span>Workspace Footer</span>
      </footer>
    </div>
  );
};
