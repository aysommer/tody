CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL);
ALTER TABLE tasks RENAME TO original_tasks;
CREATE TABLE tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    completed INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    due_date TEXT,
    priority TEXT NOT NULL DEFAULT 'not_urgent'
        CHECK (priority IN ('not_urgent', 'low', 'medium', 'high')),
    position INTEGER NOT NULL
);
INSERT INTO tasks (id, title, position)
SELECT id, title, id FROM original_tasks;
DROP TABLE original_tasks;
CREATE INDEX tasks_position ON tasks(position);
PRAGMA user_version = 1;
