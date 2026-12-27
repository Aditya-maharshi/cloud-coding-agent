CREATE TABLE runs (
  id                uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  idempotency_key   text NOT NULL UNIQUE,
  request_hash      text NOT NULL,
  repo_url          text NOT NULL,
  base_branch       text NOT NULL,
  base_sha          text,
  task              text NOT NULL,
  setup_command     text,
  test_command      text,
  status            text NOT NULL DEFAULT 'queued' CHECK (status IN
                    ('queued','running','waiting_approval','paused','succeeded','failed','cancelled')),
  pause_requested   boolean NOT NULL DEFAULT false,
  lease_owner       text,
  lease_epoch       bigint NOT NULL DEFAULT 0,
  lease_expires_at  timestamptz,
  last_seq          bigint NOT NULL DEFAULT 0,
  max_steps         int NOT NULL DEFAULT 60 CHECK (max_steps > 0),
  max_tokens        bigint NOT NULL DEFAULT 500000 CHECK (max_tokens > 0),
  tokens_used       bigint NOT NULL DEFAULT 0,
  pr_url            text,
  error             text,
  created_at        timestamptz NOT NULL DEFAULT now(),
  updated_at        timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX runs_claimable ON runs (created_at) WHERE status IN ('queued','running');

CREATE TABLE steps (
  run_id          uuid NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
  step_no         int  NOT NULL,
  thought         text NOT NULL DEFAULT '',
  tool            text NOT NULL,
  args            jsonb NOT NULL,
  args_hash       text NOT NULL,
  replay_class    text NOT NULL CHECK (replay_class IN ('pure','workspace','external')),
  status          text NOT NULL DEFAULT 'planned' CHECK (status IN
                  ('planned','awaiting_approval','started','succeeded','failed','rejected')),
  attempts        int NOT NULL DEFAULT 0,
  result          jsonb,
  checkpoint_sha  text,
  created_at      timestamptz NOT NULL DEFAULT now(),
  finished_at     timestamptz,
  PRIMARY KEY (run_id, step_no)
);

CREATE TABLE events (
  run_id      uuid NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
  seq         bigint NOT NULL,
  type        text NOT NULL,
  payload     jsonb NOT NULL,
  created_at  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (run_id, seq)
);
-- Allocate seq with: UPDATE runs SET last_seq = last_seq + 1 ... RETURNING last_seq (same transaction).

CREATE TABLE approvals (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  run_id      uuid NOT NULL,
  step_no     int  NOT NULL,
  args_hash   text NOT NULL,
  status      text NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','approved','rejected')),
  comment     text,
  decided_at  timestamptz,
  created_at  timestamptz NOT NULL DEFAULT now(),
  UNIQUE (run_id, step_no),
  FOREIGN KEY (run_id, step_no) REFERENCES steps(run_id, step_no) ON DELETE CASCADE
);
