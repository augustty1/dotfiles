return {
  "itchyny/calendar.vim",
  cmd = "Calendar",
  init = function()
    -- Este bloco roda ANTES do plugin carregar e injeta as cores do Everforest Light
    vim.api.nvim_create_autocmd("FileType", {
      group = vim.api.nvim_create_augroup("UserCalendarColors", { clear = true }),
      pattern = "calendar",
      callback = function()
        -- Altera a seleção preta horrorosa por um fundo verde suave com texto cinza escuro
        vim.api.nvim_set_hl(0, "CalendarSelect", { bg = "#e1e4bd", fg = "#5c6a72", bold = true })
        -- Ajusta também o dia atual para combinar
        vim.api.nvim_set_hl(0, "CalendarToday", { bg = "#eaedc8", fg = "#5c6a72" })
      end,
    })
  end,
}
