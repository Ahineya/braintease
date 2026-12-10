MODULE Room;

(* A five-by-five room. Tile 0 is the top left corner; 12 is the
   pillar in the middle. Both the drawing and walking use this rule. *)
PROCEDURE CanMove*(tile: INTEGER): INTEGER;
VAR column, open: INTEGER;
BEGIN
  open := 0;
  IF tile >= 5 THEN
    IF tile < 20 THEN
      column := tile;
      WHILE column >= 5 DO column := column - 5 END;
      IF column = 0 THEN open := 0
      ELSIF column = 4 THEN open := 0
      ELSIF tile = 12 THEN open := 0
      ELSE open := 1
      END
    END
  END
  RETURN open
END CanMove;

END Room.
