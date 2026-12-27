return {
  {
    'sainnhe/everforest',
    lazy = false,
    priority = 1000,
    config = function()
      vim.o.background = 'light'
      vim.g.everforest_background = 'hard'
      vim.g.everforest_transparent_background = 2
      vim.g.everforest_enable_italic = true
      vim.cmd.colorscheme('everforest')
      local hl_groups = { "Normal", "NormalNC", "SignColumn", "NvimTreeNormal" }
      for _, group in ipairs(hl_groups) do
        vim.api.nvim_set_hl(0, group, { bg = "none" })
      end
    end
  }
}
