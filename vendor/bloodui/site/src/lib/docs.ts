export type ApiRow = {
  symbol: string;
  detail: string;
};

export type ComponentDoc = {
  usage: string;
  api: ApiRow[];
};

export const componentDocs: Record<string, ComponentDoc> = {
  theme: {
    usage: `namespace app

pub fn setup(mut app: bloodui.App) fails { bloodui.AppError } {
    app.ui.Theme.dark().install(mut app)?
    let theme = app.ui.Theme.current(app)
    let _ = theme.primary
}`,
    api: [
      { symbol: "Theme.light() / Theme.dark()", detail: "Returns the light or dark token palette with radius: 8.0." },
      { symbol: "Theme.for_mode(mode)", detail: "Selects light or dark tokens from ThemeMode." },
      { symbol: "theme.install(mut app)", detail: "Stores the theme in the bloodui.App global table." },
      { symbol: "Theme.current(app)", detail: "Reads the installed theme or falls back to Theme.dark()." },
    ],
  },
  button: {
    usage: `namespace app

pub fn actions(theme: app.ui.Theme) -> bloodui.Div {
    bloodui.div().flex().flex_row().gap(8.0)
        .child(app.ui.Button.new("Save changes", theme).id("btn.save"))
        .child(app.ui.Button.new("Cancel", theme).variant(.Outline))
        .child(app.ui.Button.new("Delete", theme).variant(.Destructive).size(.Sm))
}`,
    api: [
      { symbol: "ButtonVariant", detail: "Default, Destructive, Outline, Secondary, Ghost, Link" },
      { symbol: "ButtonSize", detail: "Default (36px), Sm (32px), Lg (40px), Icon (36x36)" },
      { symbol: ".disabled(bool)", detail: "Sets NotAllowed cursor and 0.5 opacity." },
      { symbol: ".full_width(bool) / .id(str)", detail: "Stretches to 100% width or attaches an ElementId." },
    ],
  },
  badge: {
    usage: `namespace app

pub fn statuses(theme: app.ui.Theme) -> bloodui.Div {
    bloodui.div().flex().flex_row().gap(8.0)
        .child(app.ui.Badge.new("Live", theme))
        .child(app.ui.Badge.new("Queued", theme).variant(.Secondary))
        .child(app.ui.Badge.new("Failed", theme).variant(.Destructive))
        .child(app.ui.Badge.new("v0.2", theme).variant(.Outline))
}`,
    api: [
      { symbol: "BadgeVariant", detail: "Default, Secondary, Destructive, Outline" },
      { symbol: "Badge.new(label, theme)", detail: "Creates a 22px pill badge implementing IntoElement." },
      { symbol: ".id(str) / .into_div()", detail: "Attaches an ElementId or unwraps the underlying Div." },
    ],
  },
  card: {
    usage: `namespace app

pub fn billing_card(theme: app.ui.Theme) -> bloodui.Div {
    app.ui.card(theme).w(.Px(360.0))
        .child(app.ui.card_header()
            .child(app.ui.card_title("Usage", theme))
            .child(app.ui.card_description("Current billing cycle.", theme)))
        .child(app.ui.card_content()
            .child(bloodui.text("12,480 requests")))
        .child(app.ui.card_footer()
            .child(app.ui.Button.new("Upgrade", theme)))
}`,
    api: [
      { symbol: "card(theme)", detail: "Bordered surface container using theme.card and theme.radius." },
      { symbol: "card_header()", detail: "Vertical stack with 24px top/side padding and 6px gap." },
      { symbol: "card_title(text, theme)", detail: "18px heading in theme.card_foreground." },
      { symbol: "card_description(text, theme)", detail: "14px subtitle in theme.muted_foreground." },
      { symbol: "card_content() / card_footer()", detail: "24px padded body stack and horizontal action row." },
    ],
  },
  input: {
    usage: `namespace app

pub fn email_field(state: app.ui.InputState, focused: bool, theme: app.ui.Theme) -> bloodui.Div {
    app.ui.Input.new(theme)
        .id("input.email")
        .value(state.value.clone())
        .placeholder("you@example.com")
        .focused(focused)
        .into_div()
}`,
    api: [
      { symbol: "Input.new(theme)", detail: "36px full-width single-line input implementing IntoElement." },
      { symbol: ".value(str) / .placeholder(str)", detail: "Displays value in foreground or placeholder in muted_foreground." },
      { symbol: ".focused(bool) / .invalid(bool)", detail: "Switches border to theme.ring or theme.destructive." },
      { symbol: "InputState", detail: "Tracks text value with .insert(), .backspace(), .clear(), and .handle_key()." },
    ],
  },
  separator: {
    usage: `namespace app

pub fn split_section(theme: app.ui.Theme) -> bloodui.Div {
    bloodui.div().flex().flex_col().gap(12.0)
        .child(bloodui.text("General"))
        .child(app.ui.Separator.horizontal(theme))
        .child(bloodui.text("Security"))
}`,
    api: [
      { symbol: "Separator.horizontal(theme)", detail: "Full-width 1px rule in theme.border." },
      { symbol: "Separator.vertical(theme)", detail: "Full-height 1px rule in theme.border." },
      { symbol: ".orientation(SeparatorOrientation)", detail: "Horizontal or Vertical." },
      { symbol: ".thickness(f32)", detail: "Overrides the default 1.0px rule thickness." },
    ],
  },
  avatar: {
    usage: `namespace app

pub fn team_row(theme: app.ui.Theme) -> bloodui.Div {
    bloodui.div().flex().flex_row().items_center().gap(10.0)
        .child(app.ui.Avatar.new("AL", theme).size(.Sm))
        .child(app.ui.Avatar.new("GH", theme))
        .child(app.ui.Avatar.new("AT", theme).size(.Lg).image("avatar.turing"))
}`,
    api: [
      { symbol: "Avatar.new(fallback, theme)", detail: "Circular avatar with initials fallback in theme.muted." },
      { symbol: ".image(source_key)", detail: "Renders a registered bloodui.Img sprite with ObjectFit.Cover." },
      { symbol: "AvatarSize", detail: "Sm (32px), Default (40px), Lg (48px), or custom .size_px(f32)." },
    ],
  },
  progress: {
    usage: `namespace app

pub fn upload_bar(percent: f32, theme: app.ui.Theme) -> bloodui.Div {
    app.ui.Progress.new(percent, theme)
        .max(100.0)
        .height(8.0)
        .id("progress.upload")
        .into_div()
}`,
    api: [
      { symbol: "Progress.new(value, theme)", detail: "Full-width pill track with primary indicator fill." },
      { symbol: ".max(f32) / .height(f32)", detail: "Configures max value (default 100.0) and track height (default 8.0)." },
      { symbol: ".fraction()", detail: "Returns the clamped 0.0..=1.0 ratio safely handling max <= 0." },
    ],
  },
  tabs: {
    usage: `namespace app

pub fn settings_tabs(active: str, theme: app.ui.Theme) -> bloodui.Div {
    app.ui.tabs()
        .child(app.ui.tabs_list(theme)
            .child(app.ui.TabsTrigger.new("account", "Account", active == "account", theme))
            .child(app.ui.TabsTrigger.new("security", "Security", active == "security", theme)))
        .child(app.ui.tabs_content("account", active)
            .child(bloodui.text("Profile details")))
        .child(app.ui.tabs_content("security", active)
            .child(bloodui.text("Two-factor settings")))
}`,
    api: [
      { symbol: "tabs() / tabs_list(theme)", detail: "Outer vertical stack and muted segmented trigger bar." },
      { symbol: "TabsTrigger.new(value, label, active, theme)", detail: "Trigger pill with default ElementId tabs.trigger.<value>." },
      { symbol: "tabs_content(value, active_value)", detail: "Visible flex column when active, Display.None when inactive." },
    ],
  },
  dialog: {
    usage: `namespace app

pub fn confirm_modal(open: bool, theme: app.ui.Theme) -> app.ui.Dialog {
    app.ui.Dialog.new(open, theme)
        .id("dialog.delete")
        .max_width(420.0)
        .child(app.ui.dialog_header()
            .child(app.ui.dialog_title("Delete workspace", theme))
            .child(app.ui.dialog_description("This cannot be undone.", theme)))
        .child(app.ui.dialog_footer()
            .child(app.ui.Button.new("Cancel", theme).variant(.Outline))
            .child(app.ui.Button.new("Delete", theme).variant(.Destructive)))
}`,
    api: [
      { symbol: "Dialog.new(open, theme)", detail: "Hidden when closed; full-viewport backdrop + centered modal when open." },
      { symbol: ".max_width(f32) / .child(element)", detail: "Controls panel width (default 480px) and appends modal contents." },
      { symbol: "dialog_header() / dialog_footer()", detail: "Header stack and right-aligned action row." },
      { symbol: "dialog_title() / dialog_description()", detail: "Styled 18px title and 14px muted description." },
    ],
  },
  table: {
    usage: `namespace app

pub fn invoices_table(theme: app.ui.Theme) -> bloodui.Div {
    app.ui.table(theme)
        .child(app.ui.table_header(theme)
            .child(app.ui.table_row(theme)
                .child(app.ui.table_head("Invoice", theme))
                .child(app.ui.table_head("Status", theme))
                .child(app.ui.table_head("Amount", theme))))
        .child(app.ui.table_body()
            .child(app.ui.table_row(theme)
                .child(app.ui.table_cell_text("INV-001", theme))
                .child(app.ui.table_cell(app.ui.Badge.new("Paid", theme)))
                .child(app.ui.table_cell_text("$250.00", theme))))
}`,
    api: [
      { symbol: "table(theme)", detail: "Rounded bordered container clipping child rows." },
      { symbol: "table_header / table_body / table_footer", detail: "Section wrappers with muted header and footer surfaces." },
      { symbol: "table_row / table_row_selected", detail: "40px+ horizontal rows with 1px bottom border divider." },
      { symbol: "table_head / table_cell / table_cell_text / table_caption", detail: "Flex-equal header, element cell, text cell, and centered caption." },
    ],
  },
};
