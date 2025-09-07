mod new_note;
mod arguments;
mod terminal_ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //terminal_ui::draw_frame();
    arguments::arguments();
    Ok(())    
}
