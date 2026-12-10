MODULE Soko;
IMPORT Dock;

(* Ripple Freight, Bay 01. Cells count across eight columns, starting at 0.
   Ground: 0 floor, 1 wall, 2 delivery pad. Cargo is a separate layer. *)
PROCEDURE Play();
VAR ground, cargo: ARRAY 48 OF INTEGER;
    player, target, beyond, cell, column, step, key, loaded, sprite: INTEGER;
BEGIN
  Dock.Open();
  key := 82;
  WHILE key # 81 DO
    IF key = 82 THEN                        (* R: reopen the bay *)
      cell := 0; column := 0;
      WHILE cell < 48 DO
        ground[cell] := 0; cargo[cell] := 0;
        IF cell < 8 THEN ground[cell] := 1
        ELSIF cell >= 40 THEN ground[cell] := 1
        ELSIF column = 0 THEN ground[cell] := 1
        ELSIF column = 7 THEN ground[cell] := 1
        END;
        cell := cell + 1; column := column + 1;
        IF column = 8 THEN column := 0 END
      END;
      ground[21] := 1;
      ground[11] := 2; ground[30] := 2;
      cargo[19] := 1; cargo[28] := 1;
      player := 26; loaded := 0
    ELSE
      step := 0;
      IF key = 87 THEN step := -8
      ELSIF key = 83 THEN step := 8
      ELSIF key = 65 THEN step := -1
      ELSIF key = 68 THEN step := 1
      END;
      IF loaded < 2 THEN
        target := player + step;
        IF ground[target] = 1 THEN Dock.Tone(1)
        ELSIF cargo[target] = 0 THEN player := target
        ELSE
          beyond := target + step;
          IF ground[beyond] = 1 THEN Dock.Tone(1)
          ELSIF cargo[beyond] = 1 THEN Dock.Tone(1)
          ELSE
            cargo[target] := 0; cargo[beyond] := 1; player := target;
            IF ground[target] = 2 THEN loaded := loaded - 1 END;
            IF ground[beyond] = 2 THEN loaded := loaded + 1 END;
            IF loaded = 2 THEN Dock.Tone(3) ELSE Dock.Tone(2) END
          END
        END
      END
    END;
    Dock.Begin();
    cell := 0;
    WHILE cell < 48 DO
      sprite := ground[cell];
      IF cell = player THEN
        IF sprite = 2 THEN sprite := 6 ELSE sprite := 4 END
      ELSIF cargo[cell] = 1 THEN
        IF sprite = 2 THEN sprite := 5 ELSE sprite := 3 END
      END;
      Dock.Tile(sprite); cell := cell + 1
    END;
    Dock.Status(loaded);
    Dock.Present();
    key := Dock.Key()
  END;
  Dock.Close()
END Play;

BEGIN Play()
END Soko.
