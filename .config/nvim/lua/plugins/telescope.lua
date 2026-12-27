-- Antes estava preso na tag 0.1.8 (2024), que usa APIs depreciadas no
-- Neovim 0.11/0.12. Agora segue a última release estável (v0.2.x) e usa o
-- telescope-fzf-native para ordenar resultados bem mais rápido.
-- Carrega só quando um dos atalhos (ou :Telescope) é usado.
local function builtin(name)
  return function()
    require("telescope.builtin")[name]()
  end
end

return {
  {
    "nvim-telescope/telescope.nvim",
    version = "*",
    cmd = "Telescope",
    dependencies = {
      "nvim-lua/plenary.nvim",
      { "nvim-telescope/telescope-fzf-native.nvim", build = "make" },
    },
    keys = {
      { "<leader>ff", builtin("find_files"), desc = "Telescope find files" },
      { "<leader>fg", builtin("live_grep"), desc = "Telescope live grep" },
      { "<leader>fb", builtin("buffers"), desc = "Telescope buffers" },
      { "<leader>fh", builtin("help_tags"), desc = "Telescope help tags" },
    },
    config = function()
      local telescope = require("telescope")
      telescope.setup({})
      pcall(telescope.load_extension, "fzf")
    end,
  },
}
