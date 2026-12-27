-- O mason.nvim mudou de organização no GitHub (williamboman -> mason-org).
-- Antes ele era configurado duas vezes (aqui e em lsp.lua), o que gerava o
-- aviso "Ignoring duplicate registry entry" no log a cada inicialização.
-- Agora existe uma única chamada de setup.
--
-- lazy = false é a recomendação oficial do mason: ele é leve e precisa colocar
-- ~/.local/share/nvim/mason/bin no PATH cedo (o nvim-treesitter usa o
-- tree-sitter-cli instalado por ele).
return {
  {
    "mason-org/mason.nvim",
    lazy = false,
    opts = {},
  },
}
