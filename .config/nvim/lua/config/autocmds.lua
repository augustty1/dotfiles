local api = vim.api

local ns = api.nvim_create_namespace("paragraph-initials")

-- Tipos de arquivo permitidos
local allowed_filetypes = {
  markdown = true,
  typst = true,
  vimwiki = true,
}

-- Inverte as cores da letra inicial
local function set_highlight()
  api.nvim_set_hl(0, "ParagraphInitial", {
    reverse = true,
    bold = true,
  })
end

set_highlight()

api.nvim_create_autocmd("ColorScheme", {
  group = api.nvim_create_augroup("ParagraphInitials", { clear = true }),
  callback = set_highlight,
})

api.nvim_set_decoration_provider(ns, {
  on_win = function(_, _, buf)
    return allowed_filetypes[vim.bo[buf].filetype] == true
  end,
  on_line = function(_, _, buf, row)
    local line = api.nvim_buf_get_lines(buf, row, row + 1, false)[1]
    if not line then
      return
    end

    local col = line:find("%S")
    if not col then
      return
    end

    -- Tamanho em bytes do primeiro caractere (suporta acentos/UTF-8)
    local len = vim.str_utf_end(line, col) + 1

    api.nvim_buf_set_extmark(buf, ns, row, col - 1, {
      end_col = col - 1 + len,
      hl_group = "ParagraphInitial",
      priority = 300,
      ephemeral = true,
    })
  end,
})

-- ---------------------------------------------------------------------------
-- Pequenas conveniências
-- ---------------------------------------------------------------------------
local general = api.nvim_create_augroup("UserGeneral", { clear = true })

-- Destaca brevemente o texto copiado com `y`
api.nvim_create_autocmd("TextYankPost", {
  group = general,
  callback = function()
    vim.hl.on_yank()
  end,
})

-- Ao reabrir um arquivo, volta o cursor para a última posição editada
api.nvim_create_autocmd("BufReadPost", {
  group = general,
  callback = function(ev)
    local ft = vim.bo[ev.buf].filetype
    if ft == "gitcommit" or ft == "gitrebase" or vim.b[ev.buf].last_loc_restored then
      return
    end
    vim.b[ev.buf].last_loc_restored = true
    local mark = api.nvim_buf_get_mark(ev.buf, '"')
    local lcount = api.nvim_buf_line_count(ev.buf)
    if mark[1] > 0 and mark[1] <= lcount then
      pcall(api.nvim_win_set_cursor, 0, mark)
    end
  end,
})
