-- Lean 4. O lean.nvim cuida sozinho do servidor de linguagem (leanls), que vem
-- junto com o Lean instalado pelo elan -- por isso ele NÃO entra na lista do
-- Mason em lsp.lua. Os atalhos gerais de LSP (gd, gr, K, ...) continuam valendo.
--
-- Abra o arquivo dentro da pasta do projeto (onde fica o lean-toolchain): é
-- assim que o elan sabe qual versão do Lean usar.
--
-- Atalhos principais (<LocalLeader> = espaço espaço, ver keymaps.lua):
--   <LocalLeader>i      abre/fecha o infoview (painel com os objetivos da prova)
--   <LocalLeader><Tab>  pula para o infoview (e de volta)
--   <LocalLeader>r      recarrega o arquivo no servidor
--   <LocalLeader>s      aceita a sugestão "Try this"
--   <LocalLeader>\      mostra como digitar o símbolo sob o cursor
--   <leader>fl          busca teoremas no Loogle (precisa de internet)
-- Símbolos: digite \to, \forall, \and, \N ... e continue com espaço.
return {
  "Julian/lean.nvim",
  event = { "BufReadPre *.lean", "BufNewFile *.lean" },
  dependencies = { "nvim-telescope/telescope.nvim" },
  keys = {
    { "<leader>fl", "<cmd>Telescope loogle<CR>", ft = "lean", desc = "Telescope Loogle (Lean)" },
  },
  init = function()
    ---@module 'lean'
    ---@type lean.Config
    vim.g.lean_config = {
      mappings = true,
      abbreviations = {
        -- Abreviações extras que o Software Foundations define para o VS Code
        extra = {
          tc = "⦂",
          llrr = "↞↠",
        },
      },
    }
  end,
}
