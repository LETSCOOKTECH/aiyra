export async function checkSystemStatus(): Promise<void> {
  // In a future step, this will query the backend for system health
  // return invoke<SystemStatus>('get_system_status');
  return Promise.resolve();
}
