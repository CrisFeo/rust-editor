use crate::*;
use ropey::Rope;

const HELP_TEXT: &str = "
`s` split selection into matches
`r` split selection around matches
";

mode!(
  SplitType,
  "split (choose type)",
  HELP_TEXT,
  |key, _ctx| {
    use crate::Key::*;
    match key {
      Char('s') => vec![Split::switch_to(false)],
      Char('r') => vec![Split::switch_to(true)],
      _ => vec![Normal::switch_to()],
    }
  }
);

#[derive(Debug, Clone)]
enum ModeResult {
  Empty,
  Error,
  Ok(Vec<Selection>),
}

#[derive(Debug, Clone)]
pub struct Split {
  reject: bool,
  editor: MiniEditor,
  preview: ModeResult,
}

impl Split {
  pub fn switch_to(reject: bool) -> UpdateCommand {
    let mode = Self {
      reject,
      editor: Default::default(),
      preview: ModeResult::Empty,
    };
    UpdateCommand::SwitchMode(Box::new(mode))
  }
}

impl Mode for Split {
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
        let result = match self.reject {
          true => reject(
            &ctx.buffer.contents,
            &ctx.buffer.selections,
            &command,
          ),
          false => accept(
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
      ModeResult::Ok(x) if x.is_empty() => "[_]",
      ModeResult::Ok(_) => "[*]",
    };
    format!("split {} > {}", match_indicator, self.editor.value)
      .into()
  }

  fn preview_selections(&self) -> Option<&Vec<Selection>> {
    match &self.preview {
      ModeResult::Error => None,
      ModeResult::Empty => None,
      ModeResult::Ok(x) if x.is_empty() => None,
      ModeResult::Ok(x) => Some(x),
    }
  }
}

fn update_preview(mode: &mut Split, buffer: &Buffer) {
  let command = mode.editor.value.to_string();
  let result = match mode.reject {
    true => {
      reject(&buffer.contents, &buffer.selections, &command)
    }
    false => {
      accept(&buffer.contents, &buffer.selections, &command)
    }
  };
  mode.preview = result;
}

fn accept(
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
  let mut new_selections = vec![];
  for selection in selections.iter() {
    let results =
      regex.find(contents, selection.start(), selection.end());
    for (start, end) in results {
      new_selections.push(Selection::new_at_end(start, end));
    }
  }
  ModeResult::Ok(new_selections)
}

fn reject(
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
  let mut new_selections = vec![];
  for selection in selections.iter() {
    let mut next_start = selection.start();
    let results =
      regex.find(contents, selection.start(), selection.end());
    for (match_start, match_end) in results {
      if match_start > selection.start() {
        new_selections.push(Selection::new_at_end(
          next_start,
          match_start.saturating_sub(1),
        ));
      }
      next_start = match_end.saturating_add(1);
    }
    if next_start < selection.end() {
      new_selections.push(Selection::new_at_end(
        next_start,
        selection.end(),
      ));
    }
  }
  ModeResult::Ok(new_selections)
}
