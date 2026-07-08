import { invoke } from './tauri';

export interface WorkspaceInfo {
  id: string;
  name: string;
  root_path: string;
}

export async function createWorkspace(name: string): Promise<WorkspaceInfo> {
  return invoke<WorkspaceInfo>('create_workspace', { name });
}

export async function executeGoal(goal: string, workspaceId: string): Promise<void> {
  return invoke<void>('execute_goal', { goal, workspaceId });
}
