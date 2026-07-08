import React, { useEffect } from 'react';
import { Layout } from './Layout';
import { checkSystemStatus } from '../services/runtime';
import { useRuntimeStore } from '../stores/runtimeStore';

const App: React.FC = () => {
  const setStatus = useRuntimeStore(state => state.setStatus);

  useEffect(() => {
    // Bootstrapping the application
    checkSystemStatus().then(() => {
      setStatus('ready');
    }).catch(() => {
      setStatus('error');
    });
  }, [setStatus]);

  return <Layout />;
};

export default App;
