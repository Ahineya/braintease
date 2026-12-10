MODULE Walk;
IMPORT Room, Console, WalkIO;

PROCEDURE Draw(player: INTEGER);
VAR tile, column: INTEGER;
BEGIN
  tile := 0;
  WHILE tile < 25 DO
    column := 0;
    WHILE column < 5 DO
      IF tile = player THEN Console.Char(64)       (* @ *)
      ELSIF Room.CanMove(tile) = 1 THEN Console.Char(46)   (* . *)
      ELSE Console.Char(35)                        (* # *)
      END;
      tile := tile + 1;
      column := column + 1
    END;
    Console.Ln()
  END
END Draw;

PROCEDURE Play();
VAR player, candidate, key: INTEGER;
BEGIN
  player := 6;
  WalkIO.Help();
  Draw(player);
  key := 0;
  WHILE key # 81 DO
    key := Console.Key();
    IF key >= 97 THEN
      IF key <= 122 THEN key := key - 32 END
    END;
    candidate := player;
    IF key = 87 THEN candidate := player - 5       (* W *)
    ELSIF key = 65 THEN candidate := player - 1    (* A *)
    ELSIF key = 83 THEN candidate := player + 5    (* S *)
    ELSIF key = 68 THEN candidate := player + 1    (* D *)
    END;
    IF candidate # player THEN
      WalkIO.Redraw();
      IF Room.CanMove(candidate) = 1 THEN player := candidate
      END;
      Draw(player);
      IF player # candidate THEN WalkIO.Bump() END
    END
  END;
  Console.Ln()
END Play;

BEGIN Play()
END Walk.
