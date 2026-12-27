return {
  {
    "chomosuke/typst-preview.nvim",
    ft = "typst", -- antes carregava em todo início do nvim (lazy = false)
    version = "1.*",
    opts = {}, -- lazy.nvim chama setup({}) automaticamente
  },
}
