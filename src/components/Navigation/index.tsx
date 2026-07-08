import React from 'react';
import './Navigation.css';

export const Navigation: React.FC = () => {
  return (
    <nav className="aiyra-navigation">
      <div className="nav-header">
        <h2>AIYRA</h2>
      </div>
      <ul className="nav-links">
        <li className="nav-item active">Workspaces</li>
        <li className="nav-item">Agents</li>
        <li className="nav-item">Models</li>
        <li className="nav-item">Tools</li>
        <li className="nav-item">Memory</li>
        <li className="nav-item">Settings</li>
      </ul>
    </nav>
  );
};
