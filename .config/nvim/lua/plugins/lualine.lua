return {
  "nvim-lualine/lualine.nvim",
  dependencies = { "nvim-tree/nvim-web-devicons" },
  config = function()
    require("lualine").setup({
      options = {
        theme = "auto", -- Tenta seguir o seu colorscheme
        component_separators = "", -- Remove as divisórias internas
        section_separators = { left = '', right =''  }, -- Bordas arredondadas
      },
      sections = {
        lualine_a = { { "mode", separator = { left = "" } } },
        lualine_b = { "filename", "branch", "diff" },
        lualine_c = { "%=", -- Centraliza os próximos itens
        },
        lualine_x = { "diagnostics", "filetype" },
        lualine_y = { "progress" },
        lualine_z = { { "location", separator = { right = "" } } },
      },
    })
  end,
}
