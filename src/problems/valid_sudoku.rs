use std::collections::HashSet;

pub struct Solution;

impl Solution {
    pub fn is_valid_sudoku_brute_force(_board: Vec<Vec<char>>) -> bool {
        for row in 0..9 {
            let mut seen = [false; 9];
            for col in 0..9 {
                if _board[row][col] != '.' {
                    let num = (_board[row][col] as u8 - b'1') as usize;
                    if seen[num] {
                        return false;
                    }
                    seen[num] = true;
                }
            }
        }

        for col in 0..9 {
            let mut seen = [false; 9];
            for row in 0..9 {
                if _board[row][col] != '.' {
                    let num = (_board[row][col] as u8 - b'1') as usize;
                    if seen[num] {
                        return false;
                    }
                    seen[num] = true;
                }
            }
        }

        for block_row in 0..3 {
            for block_col in 0..3 {
                let mut seen = [false; 9];
                for i in 0..3 {
                    for j in 0..3 {
                        let row = block_row * 3 + i;
                        let col = block_col * 3 + j;
                        if _board[row][col] != '.' {
                            let num = (_board[row][col] as u8 - b'1') as usize;
                            if seen[num] {
                                return false;
                            }
                            seen[num] = true;
                        }
                    }
                }
            }
        }

        true
    }

    pub fn is_valid_sudoku_hash_set(board: Vec<Vec<char>>) -> bool {
        let mut rows: Vec<HashSet<u8>> = vec![HashSet::new(); 9];
        let mut cols: Vec<HashSet<u8>> = vec![HashSet::new(); 9];
        let mut blocks: Vec<HashSet<u8>> = vec![HashSet::new(); 9];

        for row in 0..9 {
            for col in 0..9 {
                if board[row][col] != '.' {
                    let num = board[row][col] as u8 - b'1';

                    if !rows[row].insert(num)
                        || !cols[col].insert(num)
                        || !blocks[(row / 3) * 3 + col / 3].insert(num)
                    {
                        return false;
                    }
                }
            }
        }

        true
    }

    pub fn is_valid_sudoku_bitwise(board: Vec<Vec<char>>) -> bool {
        let mut rows = [0u16; 9];
        let mut cols = [0u16; 9];
        let mut blocks = [0u16; 9];

        for row in 0..9 {
            for col in 0..9 {
                if board[row][col] != '.' {
                    let num = (board[row][col] as u8 - b'1') as u16;
                    let mask = 1 << num;

                    if (rows[row] & mask) != 0
                        || (cols[col] & mask) != 0
                        || (blocks[(row / 3) * 3 + col / 3] & mask) != 0
                    {
                        return false;
                    }

                    rows[row] |= mask;
                    cols[col] |= mask;
                    blocks[(row / 3) * 3 + col / 3] |= mask;
                }
            }
        }

        true
    }
}
