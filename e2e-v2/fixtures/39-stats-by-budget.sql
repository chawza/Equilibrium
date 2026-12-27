PRAGMA foreign_keys = ON;

INSERT INTO tags (id, name, color) VALUES
  (1, 'food', 'orange'),
  (2, 'transport', 'teal');

INSERT INTO budgets (id, name, status, start_date, end_date) VALUES
  (1, 'September', 'closed', '2026-09-01', '2026-09-30'),
  (2, 'October', 'closed', '2026-10-01', '2026-10-31'),
  (3, 'November', 'closed', '2026-11-01', '2026-11-30'),
  (4, 'Far future plan', 'plan', '2099-01-01', '2099-01-31');

INSERT INTO records (id, budget_id, type, emoji, label, amount) VALUES
  (1, 1, 'outflow', '🛒', 'Groceries', 200000),
  (2, 2, 'outflow', '🛒', 'Groceries', 300000),
  (3, 3, 'outflow', '🚆', 'Train', 100000),
  (4, 4, 'outflow', '🛒', 'Groceries', 900000);

INSERT INTO record_tags (record_id, tag_id) VALUES (1, 1), (2, 1), (3, 2), (4, 1);
