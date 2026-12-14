DELETE FROM user_log 
WHERE id NOT IN (
    SELECT MIN(id) 
    FROM user_log 
    GROUP BY user_id, grid
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_user_log_unique_visitor 
ON user_log (user_id, grid);
