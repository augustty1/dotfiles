-- Ordem importa: o <leader> precisa ser definido antes do lazy.nvim carregar
-- os plugins, senão os atalhos declarados nos specs usam o leader antigo.
require("config.options")
require("config.keymaps")
require("config.autocmds")
require("config.lazy")
