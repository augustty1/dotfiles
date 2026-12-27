-- Servidores que o Mason deve manter instalados. É a união das duas listas
-- que existiam antes (em lsp.lua e mason.lua).
local servers = {
  "lua_ls", -- Lua
  "clangd", -- C e C++
  "rust_analyzer", -- Rust
  "ruby_lsp", -- Ruby
  "marksman", -- Markdown
  "millet", -- SML (Standard ML)
  "tclsp", -- TCL (o nome antigo "tcl_ls" não existe no mason-lspconfig)
}

-- Estes servidores são pacotes npm: só tentamos instalá-los se o npm existir,
-- senão o Mason mostraria um erro de instalação a cada vez que o nvim abre.
local npm_servers = {
  "html", -- HTML
  "cssls", -- CSS
  "pyright", -- Python
  "svlangserver", -- Verilog / SystemVerilog
}
if vim.fn.executable("npm") == 1 then
  vim.list_extend(servers, npm_servers)
end

return {
  {
    "neovim/nvim-lspconfig",
    event = { "BufReadPre", "BufNewFile" },
    dependencies = {
      "mason-org/mason.nvim",
      "mason-org/mason-lspconfig.nvim",
      "saghen/blink.cmp",
    },
    config = function()
      -- Configuração comum a todos os servidores (API nativa do Neovim 0.11+)
      vim.lsp.config("*", {
        capabilities = require("blink.cmp").get_lsp_capabilities(),
      })

      -- O lazydev.nvim (ver lazydev.lua) cuida das bibliotecas do Neovim para
      -- o lua_ls, sem precisar indexar todo o runtimepath na mão.
      vim.lsp.config("lua_ls", {
        settings = {
          Lua = {
            workspace = { checkThirdParty = false },
          },
        },
      })

      -- Atalhos só nos buffers com LSP ativo (substitui o antigo on_attach)
      vim.api.nvim_create_autocmd("LspAttach", {
        group = vim.api.nvim_create_augroup("UserLspAttach", { clear = true }),
        callback = function(ev)
          local function map(lhs, rhs, desc, extra)
            local opts = { buffer = ev.buf, silent = true, desc = desc }
            vim.keymap.set("n", lhs, rhs, vim.tbl_extend("force", opts, extra or {}))
          end

          map("gd", vim.lsp.buf.definition, "LSP: definition")
          -- nowait: o Neovim 0.11+ tem atalhos padrão grr/grn/gra/gri/grt.
          -- Sem nowait, apertar "gr" esperava o timeoutlen (1s) antes de
          -- mostrar as referências.
          map("gr", vim.lsp.buf.references, "LSP: references", { nowait = true })
          map("gi", vim.lsp.buf.implementation, "LSP: implementation")
          map("K", vim.lsp.buf.hover, "LSP: hover")
          map("<leader>rn", vim.lsp.buf.rename, "LSP: rename")
          map("<leader>ca", vim.lsp.buf.code_action, "LSP: code action")
          map("[d", function() vim.diagnostic.jump({ count = -1 }) end, "Previous diagnostic")
          map("]d", function() vim.diagnostic.jump({ count = 1 }) end, "Next diagnostic")
          map("<leader>f", function() vim.lsp.buf.format({ async = true }) end, "LSP: format")
        end,
      })

      -- vim.fn.sign_define() para diagnósticos foi removido no Neovim 0.12;
      -- os sinais agora são configurados aqui.
      vim.diagnostic.config({
        virtual_text = true,
        signs = {
          text = {
            [vim.diagnostic.severity.ERROR] = "E",
            [vim.diagnostic.severity.WARN] = "W",
            [vim.diagnostic.severity.HINT] = "H",
            [vim.diagnostic.severity.INFO] = "I",
          },
        },
        underline = true,
        update_in_insert = false,
        severity_sort = true,
      })

      -- Instala o que falta e chama vim.lsp.enable() para cada servidor
      -- instalado pelo Mason (automatic_enable é o padrão no v2).
      require("mason-lspconfig").setup({
        ensure_installed = servers,
      })
    end,
  },
}
