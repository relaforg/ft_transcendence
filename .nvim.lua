-- Config Neovim du projet, chargée au démarrage si `vim.o.exrc = true`
-- (Neovim demande d'abord de faire confiance au fichier : `:trust`).
-- Nécessite conform.nvim ; le format-on-save reste réglé dans votre config perso.

local ok, conform = pcall(require, "conform")
if not ok then
    vim.notify("ft_transcendence : conform.nvim absent, formatage du projet non configuré", vim.log.levels.WARN)
    return
end

-- oxfmt est cherché dans front/node_modules et lancé depuis le dossier de .oxfmtrc.json.
for _, ft in ipairs({ "javascript", "javascriptreact", "typescript", "typescriptreact", "json", "jsonc", "css" }) do
    conform.formatters_by_ft[ft] = { "oxfmt" }
end

-- rustfmt lit l'édition (2024) dans back/Cargo.toml.
conform.formatters_by_ft.rust = { "rustfmt" }
