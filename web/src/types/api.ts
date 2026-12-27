export type RunStatus =
  | 'queued'
  | 'running'
  | 'waiting_approval'
  | 'paused'
  | 'succeeded'
  | 'failed'
  | 'cancelled';

export interface Run {
  id: string;
  repo_url: string;
  base_branch: string;
  task: string;
  status: RunStatus;
  steps_used: number;
  tokens_used: number;
  max_steps: number;
  max_tokens: number;
  pr_url: string | null;
  error: string | null;
  created_at: string;
  updated_at: string;
}

export type ApprovalStatus = 'pending' | 'approved' | 'rejected';

export type ApprovalDecision = 'approve' | 'reject';

export interface Approval {
  id: string;
  run_id: string;
  step_no: number;
  tool: string;
  args: Record<string, unknown>;
  args_hash: string;
  status: ApprovalStatus;
}

export interface RunDetail extends Run {
  pending_approval: Approval | null;
}

export interface CreateRunRequest {
  repo_url: string;
  base_branch: string;
  task: string;
  setup_command?: string;
  test_command?: string;
  max_steps?: number;
  max_tokens?: number;
}

export interface DecideApprovalRequest {
  decision: ApprovalDecision;
  args_hash: string;
  comment?: string;
}

export type EventType =
  | 'run.status'
  | 'step.planned'
  | 'step.started'
  | 'step.output'
  | 'step.finished'
  | 'approval.requested'
  | 'approval.decided'
  | 'run.recovered'
  | 'pr.opened';

export interface RunStatusPayload {
  status: RunStatus;
  reason?: string;
}

export interface StepPlannedPayload {
  step_no: number;
  tool: string;
  args: Record<string, unknown>;
  thought: string;
}

export interface StepStartedPayload {
  step_no: number;
  attempt: number;
}

export interface StepOutputPayload {
  step_no: number;
  stream: 'stdout' | 'stderr';
  chunk: string;
}

export interface StepFinishedPayload {
  step_no: number;
  ok: boolean;
  summary: string;
}

export interface ApprovalRequestedPayload {
  approval_id: string;
  step_no: number;
}

export interface ApprovalDecidedPayload {
  approval_id: string;
  step_no: number;
  decision: ApprovalDecision;
}

export interface RunRecoveredPayload {
  epoch: number;
  from_step: number;
}

export interface PrOpenedPayload {
  url: string;
}

export interface EventPayloadMap {
  'run.status': RunStatusPayload;
  'step.planned': StepPlannedPayload;
  'step.started': StepStartedPayload;
  'step.output': StepOutputPayload;
  'step.finished': StepFinishedPayload;
  'approval.requested': ApprovalRequestedPayload;
  'approval.decided': ApprovalDecidedPayload;
  'run.recovered': RunRecoveredPayload;
  'pr.opened': PrOpenedPayload;
}

interface BaseEvent<T extends EventType> {
  run_id: string;
  seq: number;
  type: T;
  payload: EventPayloadMap[T];
  created_at: string;
}

export type AgentEvent = {
  [K in EventType]: BaseEvent<K>;
}[EventType];

export interface DiffResponse {
  base_sha: string;
  head_sha: string;
  patch: string;
  truncated: boolean;
}

export interface ApiError {
  error: {
    code: string;
    message: string;
  };
}
