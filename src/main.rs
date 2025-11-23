use std::io;
const IA: char = 'x';
const JOGADOR: char = 'o';

fn funcao_conversao(posicao_escolhida: i32, jogador_da_vez: char, tabuleiro: &mut [[char; 3]; 3]) -> bool {
    let linha = (posicao_escolhida - 1) / 3;
    let coluna = (posicao_escolhida - 1) % 3;

    if tabuleiro[linha as usize][coluna as usize] != IA && tabuleiro[linha as usize][coluna as usize] != JOGADOR {
        tabuleiro[linha as usize][coluna as usize] = jogador_da_vez;
        true
    } else {
        println!("Célula já ocupada! Tente novamente!");
        false
    }
}

fn mostrar_tabuleiro(tabuleiro: &[[char; 3]; 3]) {
    println!("-------------");
    for linha in tabuleiro {
        print!("|");
        for &celula in linha {
            print!(" {} |", celula);
        }
        println!();
    }
}

fn determinar_final_jogo(tabuleiro: &[[char; 3]; 3]) -> Option<char> {
    for coluna in 0..3 {
        if tabuleiro[0][coluna] != ' ' && tabuleiro[0][coluna] == tabuleiro[1][coluna] && tabuleiro[1][coluna] == tabuleiro[2][coluna] {
            return Some(tabuleiro[0][coluna]);
        }
    }

    for linha in 0..3 {
        if tabuleiro[linha][0] != ' ' && tabuleiro[linha][0] == tabuleiro[linha][1] && tabuleiro[linha][1] == tabuleiro[linha][2] {
            return Some(tabuleiro[linha][0]);
        }
    }

    if tabuleiro[0][0] != ' ' && tabuleiro[0][0] == tabuleiro[1][1] && tabuleiro[1][1] == tabuleiro[2][2] {
        return Some(tabuleiro[0][0]);
    }

    if tabuleiro[0][2] != ' ' && tabuleiro[0][2] == tabuleiro[1][1] && tabuleiro[1][1] == tabuleiro[2][0] {
        return Some(tabuleiro[0][2]);
    }

    None
}

fn determinar_todas_casas_ocupadas(tabuleiro: &[[char; 3]; 3]) -> bool {
    for linha in 0..3 {
        for coluna in 0..3 {
            if tabuleiro[linha][coluna] != IA && tabuleiro[linha][coluna] != JOGADOR {
                return false;
            }

        }
    }

    true
}

fn minimax(tabuleiro: &mut [[char; 3]; 3], maximizando: bool) -> i32 {
    if let Some(vencedor) = determinar_final_jogo(tabuleiro) {
        return match vencedor {
            IA => 1,
            JOGADOR => -1,
            _ => 0,
        };
    }

    if determinar_todas_casas_ocupadas(tabuleiro) {
        return 0;
    }

    if maximizando {
        let mut melhor = i32::MIN;
        for i in 0..3 {
            for j in 0..3 {
                if tabuleiro[i][j] != IA && tabuleiro[i][j] != JOGADOR {
                    tabuleiro[i][j] = IA;
                    let valor = minimax(tabuleiro, false);
                    tabuleiro[i][j] = ' ';
                    melhor = melhor.max(valor);
                }
            }
        }
        melhor
    } else {
        let mut pior = i32::MAX;
        for i in 0..3 {
            for j in 0..3 {
                if tabuleiro[i][j] != IA && tabuleiro[i][j] != JOGADOR {
                    tabuleiro[i][j] = JOGADOR;
                    let valor = minimax(tabuleiro, true);
                    tabuleiro[i][j] = ' ';
                    pior = pior.min(valor);
                }
            }
        }
        pior
    }
}


fn melhor_jogada(tabuleiro: &mut [[char; 3]; 3]) -> (usize, usize) {
    let mut melhor_valor = i32::MIN;
    let mut melhor_movimento = (0, 0);

    for i in 0..3 {
        for j in 0..3 {
            if tabuleiro[i][j] == ' ' {
                tabuleiro[i][j] = IA;
                let valor = minimax(tabuleiro, false);
                tabuleiro[i][j] = ' ';

                if valor > melhor_valor {
                    melhor_valor = valor;
                    melhor_movimento = (i, j);
                }
            }
        }
    }

    melhor_movimento
}


fn main() {
    println!("Jogo da velha com Minimax - João Pedro de França Barboza");
    let mut tabuleiro = [[' '; 3]; 3];
    let mut jogador_da_vez: char = JOGADOR;
    let mut escolha_atual_string = String::new();
    loop {
        mostrar_tabuleiro(&tabuleiro);

        if let Some(v) = determinar_final_jogo(&tabuleiro) {
            let vencedor: &str;
            if v == 'x' {
                vencedor = "IA";
            } else {
                vencedor = "JOGADOR";
            }

            println!("Jogo finalizado! Vencedor: {}", vencedor);
            break;
        }

        if determinar_todas_casas_ocupadas(&tabuleiro) {
            println!("Jogo finalizado! Empate!");
            break;
        }

        if jogador_da_vez == IA {
            println!("O NPC está jogando...");
            let (i, j) = melhor_jogada(&mut tabuleiro);
            tabuleiro[i][j] = IA;
            jogador_da_vez = JOGADOR;
        } else {
            escolha_atual_string.clear();
            let _ = io::stdin().read_line(&mut escolha_atual_string);
            match escolha_atual_string.trim().parse::<i32>() {
                Err(_) => {
                    println!("Entrada inválida. Tente usar um inteiro.");
                }
                Ok(escolha_atual) => {
                    if escolha_atual >= 1 && escolha_atual <= 9 {
                        if funcao_conversao(escolha_atual, jogador_da_vez, &mut tabuleiro) {
                            jogador_da_vez = IA;
                        }
                    } else {
                        println!("Entrada inválida. O tabuleiro só tem 9 células. Digite um número entre 1 e 9.");
                    }
                }
            }
        }
    }
}
