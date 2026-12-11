-- Fixture for 13-budget-status — one plan budget starting next month, so it
-- does not auto-activate when its budget form opens.
INSERT INTO budgets (id, name, status, start_date, end_date) VALUES
  (1, 'Plan Budget', 'plan', date('now','start of month','+1 month'), date('now','start of month','+2 months','-1 day'));
