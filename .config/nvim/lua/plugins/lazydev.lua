-- Configura o lua_ls para entender a API do Neovim (vim.*, vim.uv, plugins)
-- só quando você edita arquivos Lua. Substitui o antigo
-- `workspace.library = vim.api.nvim_get_runtime_file("", true)`, que fazia o
-- lua_ls indexar TODOS os plugins em qualquer projeto Lua.
return {
  "folke/lazydev.nvim",
  ft = "lua",
  opts = {
    library = {
      { path = "${3rd}/luv/library", words = { "vim%.uv" } },
    },
  },
}
