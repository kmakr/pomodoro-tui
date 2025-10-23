use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame, Terminal,
};
use std::{
    env,
    error::Error,
    io,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq)]
enum TimerState {
    Idle,
    Running,
    Paused,
    Completed,
}

struct PomodoroTimer {
    state: TimerState,
    total_duration: Duration,
    remaining_duration: Duration,
    last_tick: Instant,
}

impl PomodoroTimer {
    fn new(minutes: u64) -> Self {
        let duration = Duration::from_secs(minutes * 60);
        Self {
            state: TimerState::Idle,
            total_duration: duration,
            remaining_duration: duration,
            last_tick: Instant::now(),
        }
    }

    fn start(&mut self) {
        if self.state == TimerState::Idle || self.state == TimerState::Paused {
            self.state = TimerState::Running;
            self.last_tick = Instant::now();
        }
    }

    fn pause(&mut self) {
        if self.state == TimerState::Running {
            self.state = TimerState::Paused;
        }
    }

    fn reset(&mut self) {
        self.state = TimerState::Idle;
        self.remaining_duration = self.total_duration;
        self.last_tick = Instant::now();
    }

    fn tick(&mut self) {
        if self.state == TimerState::Running {
            let now = Instant::now();
            let elapsed = now.duration_since(self.last_tick);
            self.last_tick = now;

            if let Some(new_remaining) = self.remaining_duration.checked_sub(elapsed) {
                self.remaining_duration = new_remaining;
            } else {
                self.remaining_duration = Duration::ZERO;
                self.state = TimerState::Completed;
            }
        }
    }

    fn get_minutes(&self) -> u64 {
        self.remaining_duration.as_secs() / 60
    }

    fn get_seconds(&self) -> u64 {
        self.remaining_duration.as_secs() % 60
    }

    fn get_progress(&self) -> f64 {
        let elapsed = self.total_duration.as_secs() - self.remaining_duration.as_secs();
        elapsed as f64 / self.total_duration.as_secs() as f64
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // Parse command line arguments for custom duration
    let args: Vec<String> = env::args().collect();
    let minutes = if args.len() > 1 {
        args[1].parse::<u64>().unwrap_or(25)
    } else {
        25
    };

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app and run it
    let mut timer = PomodoroTimer::new(minutes);
    let res = run_app(&mut terminal, &mut timer);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("Error: {}", err);
    }

    Ok(())
}

fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    timer: &mut PomodoroTimer,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|f| ui(f, timer))?;

        // Update timer
        timer.tick();

        // Handle input with timeout
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char(' ') => {
                        if timer.state == TimerState::Running {
                            timer.pause();
                        } else {
                            timer.start();
                        }
                    }
                    KeyCode::Char('r') => timer.reset(),
                    _ => {}
                }
            }
        }
    }
}

fn ui(f: &mut Frame, timer: &PomodoroTimer) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Length(7),
                Constraint::Length(3),
                Constraint::Min(3),
            ]
            .as_ref(),
        )
        .split(f.area());

    // Title
    let title = Paragraph::new("Pomodoro Timer")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Timer display
    let minutes = timer.get_minutes();
    let seconds = timer.get_seconds();
    let time_text = format!("{:02}:{:02}", minutes, seconds);

    let state_text = match timer.state {
        TimerState::Idle => "Ready to start",
        TimerState::Running => "Running...",
        TimerState::Paused => "Paused",
        TimerState::Completed => "Completed!",
    };

    let (time_color, state_color) = match timer.state {
        TimerState::Idle => (Color::White, Color::Gray),
        TimerState::Running => (Color::Green, Color::Green),
        TimerState::Paused => (Color::Yellow, Color::Yellow),
        TimerState::Completed => (Color::Red, Color::Red),
    };

    let timer_display = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                time_text,
                Style::default()
                    .fg(time_color)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                state_text,
                Style::default()
                    .fg(state_color)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Time"));
    f.render_widget(timer_display, chunks[1]);

    // Progress bar
    let progress = timer.get_progress();
    let gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title("Progress"))
        .gauge_style(Style::default().fg(Color::Green).bg(Color::Black))
        .percent((progress * 100.0) as u16);
    f.render_widget(gauge, chunks[2]);

    // Controls
    let controls = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("[Space]", Style::default().fg(Color::Yellow)),
            Span::raw(" Start/Pause  "),
            Span::styled("[R]", Style::default().fg(Color::Yellow)),
            Span::raw(" Reset  "),
            Span::styled("[Q]", Style::default().fg(Color::Yellow)),
            Span::raw(" Quit"),
        ]),
    ])
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Controls"));
    f.render_widget(controls, chunks[3]);
}
