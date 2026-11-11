-- Rust
vim.lsp.config("rust_analyzer", {})
vim.lsp.enable("rust_analyzer")

local function dotenv(key)
    for line in io.lines(".env") do
        local value = line:match("^" .. key .. "=(.*)$")
        if value then
            return value
        end
    end
end

-- SQL (sqls.nvim adds :SqlsExecuteQuery, :SqlsSwitchDatabase, ...)
vim.lsp.config("sqls", {
    settings = {
        sqls = {
            connections = {
                {
                    driver = "sqlite3",
                    dataSourceName = dotenv("DATABASE_URL"),
                },
            },
        },
    },
})
vim.lsp.enable("sqls")
