use crate::*;
use ropey::Rope;

const HELP_TEXT: &str = "
`h` move active active anchor backward to match
`l` move active active anchor forward to match
";

mode!(
  SeekDirection,
  "seek (choose direction) ",
  HELP_TEXT,
  |key, _ctx| {
    use crate::Key::*;
    match key {
      Char('h') => vec![Seek::switch_to(true)],
      Char('l') => vec![Seek::switch_to(false)],
      _ => vec![Normal::switch_to()],
    }
  }
);

#[derive(Debug, Clone)]
enum ModeResult {
  Empty,
  Error,
  Same,
  Ok(Vec<Selection>),
}

#[derive(Debug, Clone)]
pub struct Seek {
  reverse: bool,
  editor: MiniEditor,
  preview: ModeResult,
}

impl Seek {
  pub fn switch_to(reverse: bool) -> UpdateCommand {
    let mode = Self {
      reverse,
      editor: Default::default(),
      preview: ModeResult::Empty,
    };
    UpdateCommand::SwitchMode(Box::new(mode))
  }
}

impl Mode for Seek {
  fn update(
    &mut self,
    ctx: ModeContext,
    key: Key,
  ) -> Vec<UpdateCommand> {
    match self.editor.update(key) {
      MiniEditorCommand::Cancel => {
        return vec![Normal::switch_to()]
      }
      MiniEditorCommand::Update => {
        update_preview(self, ctx.buffer)
      }
      MiniEditorCommand::Submit => {
        let command = self.editor.value.to_string();
        let result = match self.reverse {
          true => reverse(
            &ctx.buffer.contents,
            &ctx.buffer.selections,
            &command,
          ),
          false => forward(
            &ctx.buffer.contents,
            &ctx.buffer.selections,
            &command,
          ),
        };
        if let ModeResult::Ok(selections) = result {
          ctx.buffer.primary_selection =
            selections.len().saturating_sub(1);
          ctx.buffer.set_selections(selections);
        }
        return vec![Normal::switch_to()];
      }
      MiniEditorCommand::None => {}
    }
    vec![]
  }

  fn status(&self) -> CowStr<'_> {
    let match_indicator = match &self.preview {
      ModeResult::Error => "[!]",
      ModeResult::Empty => "[_]",
      ModeResult::Same => "[_]",
      ModeResult::Ok(_) => "[*]",
    };
    format!("seek {} > {}", match_indicator, self.editor.value)
      .into()
  }

  fn preview_selections(&self) -> Option<&Vec<Selection>> {
    match &self.preview {
      ModeResult::Error => None,
      ModeResult::Empty => None,
      ModeResult::Same => None,
      ModeResult::Ok(x) => Some(x),
    }
  }
}

fn update_preview(mode: &mut Seek, buffer: &Buffer) {
  let command = mode.editor.value.to_string();
  let result = match mode.reverse {
    true => {
      reverse(&buffer.contents, &buffer.selections, &command)
    }
    false => {
      forward(&buffer.contents, &buffer.selections, &command)
    }
  };
  mode.preview = result;
}

fn forward(
  contents: &Rope,
  selections: &[Selection],
  pattern: &str,
) -> ModeResult {
  if pattern.is_empty() {
    return ModeResult::Empty;
  }
  let Some(regex) = Regex::new(pattern) else {
    return ModeResult::Error;
  };
  let mut changed = false;
  let mut new_selections = vec![];
  for selection in selections.iter() {
    let contents_end = contents.len_chars().saturating_sub(1);
    // begin the search from the character after the active anchor to allow
    // seeking to the next instance of the character under the cursor
    let start =
      selection.cursor().saturating_add(1).min(contents_end);
    let result =
      regex.find(contents, start, contents_end).next();
    let new_selection = match result {
      Some((start, end)) => {
        changed = true;
        move_cursor(*selection, start, end)
      }
      None => *selection,
    };
    new_selections.push(new_selection);
  }
  if changed {
    ModeResult::Ok(new_selections)
  } else {
    ModeResult::Same
  }
}

fn reverse(
  contents: &Rope,
  selections: &[Selection],
  pattern: &str,
) -> ModeResult {
  if pattern.is_empty() {
    return ModeResult::Empty;
  }
  let Some(regex) = Regex::new(pattern) else {
    return ModeResult::Error;
  };
  let mut changed = false;
  let mut new_selections = vec![];
  for selection in selections.iter() {
    // end the search a character before the active anchor to allow seeking to
    // the previous instance of the character under the cursor
    let end = selection.cursor().saturating_sub(1);
    let result = regex.find(contents, 0, end).last();
    let new_selection = match result {
      Some((start, end)) => {
        changed = true;
        move_cursor(*selection, start, end)
      }
      None => *selection,
    };
    new_selections.push(new_selection);
  }
  if changed {
    ModeResult::Ok(new_selections)
  } else {
    ModeResult::Same
  }
}

fn move_cursor(
  selection: Selection,
  start: usize,
  end: usize,
) -> Selection {
  // update the provided selection to use the new bounds taking into account
  // the seeked anchor "crossing over" the other
  match selection.side() {
    Side::Start => {
      if end > selection.end() {
        Selection::new_at_end(selection.end(), end)
      } else {
        Selection::new_at_start(start, selection.end())
      }
    }
    Side::End => {
      if start < selection.start() {
        Selection::new_at_start(start, selection.start())
      } else {
        Selection::new_at_end(selection.start(), end)
      }
    }
  }
}
