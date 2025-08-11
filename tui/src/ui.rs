use pacman_tui_core::{Contents, Core, GhostId, MAZE_HEIGHT, MAZE_WIDTH};
use ratatui::{prelude::*, widgets::Paragraph};

pub struct UiApp<'a> {
    pub core: &'a Core,
}

pub fn ui(app: &mut UiApp, frame: &mut Frame) {
    let contents = app.core.contents();
    let mut text = Vec::new();

    for y in 0..MAZE_HEIGHT {
        let mut line = Vec::new();

        for x in 0..MAZE_WIDTH {
            // TODO: Abstract this.
            let i = y * MAZE_WIDTH + x;
            let content = contents[i];

            let span = match content {
                Contents::Empty => Span::raw(" "),
                Contents::Wall => Span::styled("X", Color::Blue),
                Contents::Pacman => Span::styled("P", Color::Yellow),
                Contents::Ghost(GhostId::Blinky) => Span::styled("G", Color::Red),
                Contents::Ghost(GhostId::Pinky) => Span::styled("G", Color::LightRed),
                Contents::Ghost(GhostId::Inky) => Span::styled("G", Color::Cyan),
                Contents::Ghost(GhostId::Clyde) => Span::styled("G", Color::LightYellow),
            };

            line.push(span);
        }

        text.push(line.into());
    }

    let para = Paragraph::new(text);

    para.render(frame.area(), frame.buffer_mut());
}
