#[cfg(test)]
mod test {
    use crate::game::board::*;
    use crate::math::xy;
    use rstest::*;

    #[fixture]
    fn board() -> Board {
        Board::new()
    }

    #[fixture]
    fn empty() -> Board {
        let mut board = Board::new();
        board.clear();
        board
    }

    #[fixture]
    fn center() -> Pos {
        xy(5, 5)
    }

    #[rstest]
    fn boardstarting_boardconfiguration(board: Board, center: Pos) {
        assert_eq!(board.n_attackers(), 24);
        assert_eq!(board.n_defenders(), 12);
        assert_eq!(board.king_position(), Some(center))
    }

    #[rstest]
    fn capturing(mut board: Board, center: Pos) {
        assert_eq!(board.n_adjacent_defenders(center), 4);
        assert_eq!(board.capture(center.down()), Ok(()));
        println!("{}", board);
        assert_eq!(board.n_adjacent_defenders(center), 3);
    }

    #[rstest]
    fn adjacency_calculators(mut board: Board, center: Pos) {
        assert_eq!(board.n_adjacent_attackers(center), 0);
        assert_eq!(board.n_adjacent_defenders(center), 4);

        let _ = board.capture(center.down());
        assert_eq!(board.n_adjacent_defenders(center), 3);
    }

    #[rstest]
    fn adjacency_at_center(mut board: Board, center: Pos) {
        assert_eq!(board.n_adjacent_attackers(center), 0);
        assert_eq!(board.n_adjacent_defenders(center), 4);

        let _ = board.capture(center.down());
        assert_eq!(board.n_adjacent_defenders(center), 3);
    }

    #[rstest]
    fn adjacency_at_border(mut board: Board) {
        let pos = xy(0, 5);
        assert_eq!(board.n_adjacent_attackers(pos), 3);
        assert_eq!(board.n_adjacent_defenders(pos), 0);

        let _ = board.capture(pos.right());
        assert_eq!(board.n_adjacent_attackers(pos), 2);
    }

    #[rstest]
    fn reachable_from(mut empty: Board) {
        assert_eq!(empty.iter_reachable_from(xy(5, 5)).count(), 20);
        assert_eq!(empty.iter_reachable_from(xy(0, 0)).count(), 20);

        empty.place_king(xy(0, 4));
        assert_eq!(empty.iter_reachable_from(xy(0, 0)).count(), 13);
    }

    #[rstest]
    fn valid_moves_center(mut empty: Board, center: Pos) {
        assert_eq!(empty.iter_valid_attacker_moves().count(), 0);
        assert_eq!(empty.iter_valid_defender_moves().count(), 0);

        empty.place_piece(center, PlayerKind::Attacker);
        assert_eq!(empty.iter_valid_attacker_moves().count(), 20);

        empty.place_piece(center, PlayerKind::Defender);
        assert_eq!(empty.iter_valid_defender_moves().count(), 20);
    }

    #[rstest]
    fn valid_moves_corner(mut empty: Board) {
        empty.clear();
        empty.place_piece(xy(0, 0), PlayerKind::Attacker);
        assert_eq!(empty.iter_valid_attacker_moves().count(), 18);

        empty.clear();
        empty.place_piece(xy(0, 0), PlayerKind::Defender);
        assert_eq!(empty.iter_valid_defender_moves().count(), 18);

        empty.clear();
        empty.place_king(xy(0, 0));
        assert_eq!(empty.iter_valid_defender_moves().count(), 20);
    }
}
