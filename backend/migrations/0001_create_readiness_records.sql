CREATE TABLE learner_readiness (
    learner_id text PRIMARY KEY,
    display_name text NOT NULL,
    hired_on date NOT NULL,
    outcome text CHECK (outcome IN ('ready', 'needs-practice')),
    reviewed_on date,
    CHECK ((outcome IS NULL) = (reviewed_on IS NULL)),
    CONSTRAINT review_on_or_after_hire CHECK (reviewed_on >= hired_on)
);
