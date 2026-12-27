-- blink.cmp substitui nvim-cmp + cmp-nvim-lsp + cmp-buffer + cmp-path +
-- cmp-cmdline + LuaSnip + cmp_luasnip. É mais rápido (matcher fuzzy em Rust),
-- expande snippets do LSP com o vim.snippet nativo e não precisa de "fontes"
-- separadas para LSP/buffer/caminhos.
return {
  "saghen/blink.cmp",
  version = "1.*", -- usa releases com binário pré-compilado do matcher
  event = "InsertEnter",
  ---@module 'blink.cmp'
  ---@type blink.cmp.Config
  opts = {
    -- Preset "enter" reproduz os atalhos que você usava no nvim-cmp:
    --   <CR>       confirma (seleciona o primeiro item automaticamente)
    --   <C-Space>  abre o menu / documentação
    --   <C-e>      cancela
    --   <C-b>/<C-f> rola a documentação
    --   <C-n>/<C-p>, <Up>/<Down> navegam
    keymap = { preset = "enter" },

    completion = {
      -- O nvim-cmp mostrava a documentação automaticamente; mantemos isso
      documentation = { auto_show = true, auto_show_delay_ms = 200 },
    },

    -- Assinatura da função enquanto você digita os argumentos
    signature = { enabled = true },

    sources = {
      default = { "lazydev", "lsp", "path", "snippets", "buffer" },
      providers = {
        lazydev = {
          name = "LazyDev",
          module = "lazydev.integrations.blink",
          score_offset = 100, -- prioriza completions da API do Neovim em Lua
        },
      },
    },

    -- Completion na linha de comando (:) fica desligada, como era antes
    -- (o cmp-cmdline estava instalado, mas nunca foi configurado).
    cmdline = { enabled = false },

    fuzzy = { implementation = "prefer_rust_with_warning" },
  },
  opts_extend = { "sources.default" },
}
