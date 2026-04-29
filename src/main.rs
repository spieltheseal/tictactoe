/*
By: <Smith>
Date: 2026-04-15
Program Details: <Single Player Tic Tac Toe>
*/

mod modules;
use crate::modules::grid::draw_grid;
use macroquad::prelude::*;
use crate::modules::text_button::TextButton;
use crate::modules::label::Label;

fn window_conf() -> Conf {
    Conf {
        window_title: "tic tac toe game".to_string(),
        window_width: 300,
        window_height: 350,
        fullscreen: false,
        high_dpi: true,
        window_resizable: false,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let btn_reset = TextButton::new(
        0.0,
        300.0,
        100.0,
        50.0,
        "RESET",
        BLUE,
        GREEN,
        20
    );
        let mut btn_selectmodex = TextButton::new(
        100.0,
        300.0,
        50.0,
        50.0,
        "X",
        BLUE,
        GREEN,
        20
    );
        let mut btn_selectmodeo = TextButton::new(
        150.0,
        300.0,
        50.0,
        50.0,
        "O",
        BLUE,
        GREEN,
        20
    );
        let btn_exit = TextButton::new(
        200.0,
        300.0,
        100.0,
        50.0,
        "EXIT",
        BLUE,
        GREEN,
        20
    );
         let mut btn_11 = TextButton::new(
        00.0,
        00.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_21 = TextButton::new(
        100.0,
        00.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_31 = TextButton::new(
        200.0,
        00.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_12 = TextButton::new(
        00.0,
        100.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_22 = TextButton::new(
        100.0,
        100.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_32 = TextButton::new(
        200.0,
        100.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_13 = TextButton::new(
        00.0,
        200.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_23 = TextButton::new(
        100.0,
        200.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
         let mut btn_33 = TextButton::new(
        200.0,
        200.0,
        100.0,
        100.0,
        "",
        BLUE,
        GREEN,
        20
    );
    let mut tttgrid: [[String; 3]; 3] = [
        ["".to_string(), "".to_string(), "".to_string()],
        ["".to_string(), "".to_string(), "".to_string()],
        ["".to_string(), "".to_string(), "".to_string()],
    ];
    let mut playermode: String = "".to_string();
    let mut moveavailable = true;
    let mut lastplayed: i32 = 0; 
        let mut lbl_11 = Label::new("", 15.0, 85.0, 150);
        let mut lbl_12 = Label::new("", 15.0, 185.0, 150);
        let mut lbl_13 = Label::new("", 15.0, 285.0, 150);
        let mut lbl_21 = Label::new("", 115.0, 85.0, 150);
        let mut lbl_22 = Label::new("", 115.0, 185.0, 150);
        let mut lbl_23 = Label::new("", 115.0, 285.0, 150);
        let mut lbl_31 = Label::new("", 215.0, 85.0, 150);
        let mut lbl_32 = Label::new("", 215.0, 185.0, 150);
        let mut lbl_33 = Label::new("", 215.0, 285.0, 150);
        let mut lbl_win = Label::new("", 25.0, 185.0, 150);
        lbl_win.with_alignment(modules::label::TextAlign::Center);
    let mut playenabled = false; 
    
    lbl_win.with_colors(BLACK, Some(BLUE));
    lbl_win.set_visible(false);
    loop {
        clear_background(BLUE);
                                        
            // buttons
            if btn_exit.click() {
            std::process::exit(0);
        }
         if btn_reset.click() {
            // Reset game state here
            playermode = "".to_string();
            tttgrid = [
                ["".to_string(), "".to_string(), "".to_string()],
                ["".to_string(), "".to_string(), "".to_string()],
                ["".to_string(), "".to_string(), "".to_string()],
            ];
            btn_selectmodex.visible = true;
            btn_selectmodeo.visible = true;
            btn_11.visible = true;
            btn_12.visible = true;
            btn_13.visible = true;
            btn_21.visible = true;
            btn_22.visible = true;
            btn_23.visible = true;
            btn_31.visible = true;
            btn_32.visible = true;
            btn_33.visible = true;
            lastplayed = 0;
            playenabled = false;
            lbl_win.set_visible(false);
            lbl_11.set_text("".to_string());
            lbl_12.set_text("".to_string());
            lbl_13.set_text("".to_string());
            lbl_21.set_text("".to_string());
            lbl_22.set_text("".to_string());
            lbl_23.set_text("".to_string());
            lbl_31.set_text("".to_string());
            lbl_32.set_text("".to_string());
            lbl_33.set_text("".to_string());
            lbl_win.set_text("".to_string());
            moveavailable = true;
        }
         if btn_selectmodex.click() {
            // Set player mode to X
            playermode = "X".to_string();
            btn_selectmodex.visible = false;
            btn_selectmodeo.visible = false;
            playenabled = true;  
        }
         if btn_selectmodeo.click() {
            // Set player mode to O
            playermode = "O".to_string();
            btn_selectmodex.visible = false;
            btn_selectmodeo.visible = false;
            playenabled = true;
        }
    
   

            //labels
   

            //win checking
        if playenabled == true {
            if tttgrid[0][0] == playermode && tttgrid[0][1] == playermode && tttgrid[0][2] == playermode || 
               tttgrid[1][0] == playermode && tttgrid[1][1] == playermode && tttgrid[1][2] == playermode || 
               tttgrid[2][0] == playermode && tttgrid[2][1] == playermode && tttgrid[2][2] == playermode || 
               tttgrid[0][0] == playermode && tttgrid[1][0] == playermode && tttgrid[2][0] == playermode || 
               tttgrid[0][1] == playermode && tttgrid[1][1] == playermode && tttgrid[2][1] == playermode || 
               tttgrid[0][2] == playermode && tttgrid[1][2] == playermode && tttgrid[2][2] == playermode || 
               tttgrid[0][0] == playermode && tttgrid[1][1] == playermode && tttgrid[2][2] == playermode || 
               tttgrid[0][2] == playermode && tttgrid[1][1] == playermode && tttgrid[2][0] == playermode {
                lbl_win.set_text("win".to_string());
                moveavailable = false;
                lbl_win.set_visible(true);
            } else if 
            tttgrid[0][0] != playermode && tttgrid[0][1] != playermode && tttgrid[0][2] != playermode && tttgrid[0][0] != "" && tttgrid[0][1] != "" && tttgrid[0][2] != "" || 
            tttgrid[1][0] != playermode && tttgrid[1][1] != playermode && tttgrid[1][2] != playermode && tttgrid[1][0] != "" && tttgrid[1][1] != "" && tttgrid[1][2] != "" || 
            tttgrid[2][0] != playermode && tttgrid[2][1] != playermode && tttgrid[2][2] != playermode && tttgrid[2][0] != "" && tttgrid[2][1] != "" && tttgrid[2][2] != "" || 
            tttgrid[0][0] != playermode && tttgrid[1][0] != playermode && tttgrid[2][0] != playermode && tttgrid[0][0] != "" && tttgrid[1][0] != "" && tttgrid[2][0] != "" || 
            tttgrid[0][1] != playermode && tttgrid[1][1] != playermode && tttgrid[2][1] != playermode && tttgrid[0][1] != "" && tttgrid[1][1] != "" && tttgrid[2][1] != "" || 
            tttgrid[0][2] != playermode && tttgrid[1][2] != playermode && tttgrid[2][2] != playermode && tttgrid[0][2] != "" && tttgrid[1][2] != "" && tttgrid[2][2] != "" || 
            tttgrid[0][0] != playermode && tttgrid[1][1] != playermode && tttgrid[2][2] != playermode && tttgrid[0][0] != "" && tttgrid[1][1] != "" && tttgrid[2][2] != "" || 
            tttgrid[0][2] != playermode && tttgrid[1][1] != playermode && tttgrid[2][0] != playermode && tttgrid[2][0] != "" && tttgrid[1][1] != "" && tttgrid[0][2] != ""{
                lbl_win.set_text("lose".to_string());
                lbl_win.set_visible(true);
                moveavailable = false;
            } else if moveavailable == false {
                lbl_win.set_text("draw".to_string());
                lbl_win.set_visible(true);
            }
        }
        if lastplayed == 0 {
        if btn_11.click() && playenabled == true {
            // Handle click for cell (1, 1)
            btn_11.visible = false;
            lastplayed = 1;
            tttgrid[0][0] = playermode.to_string(); // Example: Mark cell (1, 1) with the current player's symbol
            lbl_11.set_text(playermode.to_string()); 
        }
        if btn_12.click() && playenabled == true {
            // Handle click for cell (1, 2)
            btn_12.visible = false;
            lastplayed = 1;
            tttgrid[0][1] = playermode.to_string(); // Example: Mark cell (1, 2) with the current player's symbol
            lbl_12.set_text(playermode.to_string()); 
        }
        if btn_13.click() && playenabled == true {
            // Handle click for cell (1, 3)
            btn_13.visible = false;
            lastplayed = 1;
            tttgrid[0][2] = playermode.to_string(); // Example: Mark cell (1, 3) with the current player's symbol
            lbl_13.set_text(playermode.to_string()); 
        }
        if btn_21.click() && playenabled == true {
            // Handle click for cell (2, 1)
            btn_21.visible = false;
            lastplayed = 1;
            tttgrid[1][0] = playermode.to_string(); // Example: Mark cell (2, 1) with the current player's symbol
            lbl_21.set_text(playermode.to_string()); 
        }
        if btn_22.click() && playenabled == true {
            // Handle click for cell (2, 2)
            btn_22.visible = false;
            lastplayed = 1;
            tttgrid[1][1] = playermode.to_string(); // Example: Mark cell (2, 2) with the current player's symbol
            lbl_22.set_text(playermode.to_string()); 
        }
        if btn_23.click() && playenabled == true {
            // Handle click for cell (2, 3)
            btn_23.visible = false;
            lastplayed = 1;
            tttgrid[1][2] = playermode.to_string(); // Example: Mark cell (2, 3) with the current player's symbol
            lbl_23.set_text(playermode.to_string()); 
        }
        if btn_31.click() && playenabled == true {       
            // Handle click for cell (3, 1)
            btn_31.visible = false;
            lastplayed = 1;
            tttgrid[2][0] = playermode.to_string(); // Example: Mark cell (3, 1) with the current player's symbol
            lbl_31.set_text(playermode.to_string()); 
        }
        if btn_32.click() && playenabled == true {
            // Handle click for cell (3, 2)
            btn_32.visible = false;
            lastplayed = 1;
            tttgrid[2][1] = playermode.to_string(); // Example: Mark cell (3, 2) with the current player's symbol
            lbl_32.set_text(playermode.to_string()); 
        }
        if btn_33.click() && playenabled == true {
            // Handle click for cell (3, 3)
            btn_33.visible = false;
            lastplayed = 1;
            tttgrid[2][2] = playermode.to_string(); // Example: Mark cell (3, 3) with the current player's symbol
            lbl_33.set_text(playermode.to_string()); // Update label for cell (3, 3) with the current player's symbol
        }
      }
        // move availability checker
        if tttgrid[0][0] != "" && tttgrid[0][1] != "" && tttgrid[0][2] != "" &&
           tttgrid[1][0] != "" && tttgrid[1][1] != "" && tttgrid[1][2] != "" &&
           tttgrid[2][0] != "" && tttgrid[2][1] != "" && tttgrid[2][2] != "" {
            moveavailable = false;
           }
            // AI move
        if lastplayed == 1 && moveavailable == true {
            if tttgrid[1][1] != "" {
                if tttgrid[0][0] == "" {
                    btn_11.visible = false;
                    tttgrid[0][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_11.set_text(tttgrid[0][0].clone());
                    lastplayed = 0;
                } else if tttgrid[0][2] == "" {
                    btn_13.visible = false;
                    tttgrid[0][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_13.set_text(tttgrid[0][2].clone());
                    lastplayed = 0;
                } else if tttgrid[2][0] == "" {
                    btn_31.visible = false;
                    tttgrid[2][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_31.set_text(tttgrid[2][0].clone());
                    lastplayed = 0;
                } else if tttgrid[2][2] == "" {
                    btn_33.visible = false;
                    tttgrid[2][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_33.set_text(tttgrid[2][2].clone());
                    lastplayed = 0;
                }
            } else {
                btn_22.visible = false;
                tttgrid[1][1] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                lbl_22.set_text(tttgrid[1][1].clone());
                lastplayed = 0;
            
            }
            if tttgrid[0][0] != "" && lastplayed == 1 {
                
                  if tttgrid[0][1] == ""  {
                    btn_12.visible = false;
                    tttgrid[0][1] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_12.set_text(tttgrid[0][1].clone());
                    lastplayed = 0;
                } else if tttgrid[1][0] == "" {
                    btn_21.visible = false;
                    tttgrid[1][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_21.set_text(tttgrid[1][0].clone());
                    lastplayed = 0;
                } else if tttgrid[1][2] == "" {
                    btn_23.visible = false;
                    tttgrid[1][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_23.set_text(tttgrid[1][2].clone());
                    lastplayed = 0;
                } else if tttgrid[2][0] == "" {
                    btn_31.visible = false;
                    tttgrid[2][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_31.set_text(tttgrid[2][0].clone());
                    lastplayed = 0;
                } else if tttgrid[2][1] == "" {
                    btn_32.visible = false;
                    tttgrid[2][1] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_32.set_text(tttgrid[2][1].clone());
                    lastplayed = 0;
                } else if tttgrid[2][2] == "" {
                    btn_33.visible = false;
                    tttgrid[2][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_33.set_text(tttgrid[2][2].clone());
                    lastplayed = 0;
                }
            }
            if tttgrid[0][2] != "" && lastplayed == 1 {
                
                  if tttgrid[0][1] == ""  {
                    btn_12.visible = false;
                    tttgrid[0][1] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_12.set_text(tttgrid[0][1].clone());
                    lastplayed = 0;
                } else if tttgrid[1][2] == "" {
                    btn_23.visible = false;
                    tttgrid[1][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_23.set_text(tttgrid[1][2].clone());
                    lastplayed = 0;
                } else if tttgrid[2][2] == "" {
                    btn_33.visible = false;
                    tttgrid[2][2] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_33.set_text(tttgrid[2][2].clone());
                    lastplayed = 0;
                } else if tttgrid[1][0] == "" {
                    btn_21.visible = false;
                    tttgrid[1][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_21.set_text(tttgrid[1][0].clone());
                    lastplayed = 0;
                } else if tttgrid[2][0] == "" {
                    btn_31.visible = false;
                    tttgrid[2][0] = if playermode == "X" { "O".to_string() } else { "X".to_string() };
                    lbl_31.set_text(tttgrid[2][0].clone());
                    lastplayed = 0;
                } else if tttgrid[2][1] == "" {
                    btn_32.visible = false;
                    tttgrid[2][1] = if playermode == "X" {  "O".to_string() } else { "X".to_string() };
                    lbl_32.set_text(tttgrid[2][1].clone());
                    lastplayed = 0; 
        }
    }
}
        lbl_11.draw();
        lbl_12.draw();
        lbl_13.draw();
        lbl_21.draw();
        lbl_22.draw();
        lbl_23.draw();
        lbl_31.draw();
        lbl_32.draw();
        lbl_33.draw();
        lbl_win.draw();
        draw_grid(100.0, BLACK);
        next_frame().await;
        
    }
}
