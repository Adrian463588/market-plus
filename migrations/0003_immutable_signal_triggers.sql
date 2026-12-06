-- Append-only immutability enforcement for signal audit logs and evidence (SG-08 / R09).

CREATE TRIGGER IF NOT EXISTS trg_signal_no_update
BEFORE UPDATE ON signal
BEGIN
    SELECT RAISE(ABORT, 'signal audit log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_signal_no_delete
BEFORE DELETE ON signal
BEGIN
    SELECT RAISE(ABORT, 'signal audit log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_signal_evidence_no_update
BEFORE UPDATE ON signal_evidence
BEGIN
    SELECT RAISE(ABORT, 'signal_evidence audit log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_signal_evidence_no_delete
BEFORE DELETE ON signal_evidence
BEGIN
    SELECT RAISE(ABORT, 'signal_evidence audit log is append-only');
END;
