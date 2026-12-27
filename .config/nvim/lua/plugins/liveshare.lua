return {
  "azratul/live-share.nvim",
  -- Carrega só quando algum comando do live-share é usado
  cmd = {
    "LiveShareHostStart",
    "LiveShareJoin",
    "LiveShareStop",
    "LiveShareFollow",
    "LiveShareUnfollow",
    "LiveShareWorkspace",
    "LiveSharePeers",
    "LiveShareOpen",
    "LiveShareTerminal",
    "LiveShareDebugInfo",
    "LiveShareServer",
  },
  opts = {
    -- Antes estava o texto de exemplo do README ("your-name"); agora usa o
    -- seu usuário do sistema como nome exibido para os outros participantes.
    username = vim.env.USER or "augusto",
  },
}
