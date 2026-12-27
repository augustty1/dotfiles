vim.g.mapleader = " "
-- Prefixo dos atalhos específicos de um tipo de arquivo (hoje, só o Lean usa)
vim.g.maplocalleader = "  "

vim.keymap.set("n", "<leader>cd", vim.cmd.Ex, { desc = "Open netrw (:Ex)" })
vim.keymap.set("n", "<leader>e", "<cmd>NvimTreeToggle<CR>", { desc = "Toggle File Explorer" })
vim.keymap.set("n", "<leader>ef", "<cmd>NvimTreeFocus<CR>", { desc = "Focus File Explorer" })
