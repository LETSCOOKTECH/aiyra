import React from 'react';
import { Navigation } from '../components/Navigation';
import { Workspace } from '../components/Workspace';
import { Trace } from '../components/Trace';
import { StatusBar } from '../components/StatusBar';
import './Layout.css';

export const Layout: React.FC = () => {
  return (
    <div className="aiyra-layout">
      <div className="layout-main-panels">
        <Navigation />
        <Workspace />
        <Trace />
      </div>
      <StatusBar />
    </div>
  );
};
