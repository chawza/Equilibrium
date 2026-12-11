-- Fixture for 34-budget-auto-activate — a plan budget whose start date has
-- already arrived, plus a closed one that must never change automatically.
INSERT INTO budgets (id, name, status, start_date, end_date) VALUES
  (1, 'Started Plan', 'plan',   date('now','start of month'), date('now','start of month','+1 month','-1 day')),
  (2, 'Closed Early', 'closed', date('now','start of month'), date('now','start of month','+1 month','-1 day'));
