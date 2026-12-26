INSERT INTO budgets (id, name, status, start_date, end_date) VALUES
  (1, 'Unsaved Edits', 'active', date('now','start of month'), date('now','start of month','+1 month','-1 day'));
INSERT INTO records (id, budget_id, type, emoji, label, amount, notes) VALUES
  (1, 1, 'outflow', '🛒', 'Groceries', 500000, 'weekly'),
  (2, 1, 'outflow', '🏠', 'Rent', 900000, NULL);
INSERT INTO tags (id, name, color) VALUES (1, 'food', 'green');
INSERT INTO record_tags (record_id, tag_id) VALUES (1, 1);
