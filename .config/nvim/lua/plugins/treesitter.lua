-- nvim-treesitter na branch "main" (a "master" foi congelada e não suporta o
-- Neovim 0.12). Na main não existem mais as opções `highlight`/`indent`/
-- `ensure_installed`: o highlight é ligado com vim.treesitter.start().
-- Antes, essas opções eram ignoradas silenciosamente, então C, C++, Rust,
-- Ruby e HTML estavam SEM highlight do treesitter.
local parsers = {
  "lua",
  "c",
  "cpp",
  "rust",
  "ruby",
  "html",
  "vim",
  "vimdoc",
  "query",
  "markdown",
  "markdown_inline",
  "typst",
  "python",
  "css",
}

return {
  {
    "nvim-treesitter/nvim-treesitter",
    branch = "main",
    lazy = false, -- a branch main não suporta lazy-loading
    build = ":TSUpdate",
    config = function()
      -- Instala apenas o que estiver faltando (assíncrono, não trava o início)
      require("nvim-treesitter").install(parsers)

      vim.api.nvim_create_autocmd("FileType", {
        group = vim.api.nvim_create_augroup("UserTreesitter", { clear = true }),
        callback = function(ev)
          local lang = vim.treesitter.language.get_lang(ev.match)
          if not lang or not pcall(vim.treesitter.start, ev.buf, lang) then
            return
          end
          -- Indentação via treesitter só quando a linguagem tem query de indent
          if vim.treesitter.query.get(lang, "indents") then
            vim.bo[ev.buf].indentexpr = "v:lua.require'nvim-treesitter'.indentexpr()"
          end
        end,
      })
    end,
  },
}
