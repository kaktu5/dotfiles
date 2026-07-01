return {
  "typst-preview.nvim",

  cmd = {
    "TypstPreviewUpdate",
    "TypstPreview",
    "TypstPreviewStop",
    "TypstPreviewToggle",
    "TypstPreviewFollowCursor",
    "TypstPreviewNoFollowCursor",
    "TypstPreviewFollowCursorToggle",
    "TypstPreviewSyncCursor",
  },

  ft = { "typ" },

  after = function()
    require("typst-preview").setup({
      host = "[::1]",

      dependencies_bin = {
        tinymist = "tinymist",
        websocat = "websocat",
      },
    })
  end,
}
