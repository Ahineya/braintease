MODULE Soko;
IMPORT Dock, Levels, Files, TextIn;

(* The map sits inside a one-cell border. Missing cells and the border are
   impassable, so ragged rows and open edges never wrap into another row. *)
PROCEDURE Play(neighbours: INTEGER): INTEGER;
VAR ground, cargo: ARRAY 144 OF INTEGER;
    row, col, width, cell, c, tile, error, done, player, players, crates,
    pads, loaded, key, step, target, beyond, result: INTEGER;
BEGIN
  cell := 0;
  WHILE cell < 144 DO ground[cell] := -1; cargo[cell] := 0; cell := cell + 1 END;
  row := 0; col := 0; width := 0; error := 0; done := 0;
  players := 0; crates := 0; pads := 0; loaded := 0; player := 0;
  WHILE done = 0 DO
    c := TextIn.Get();
    IF c = -2 THEN error := 2; done := 1
    ELSIF c < 0 THEN IF col > 0 THEN row := row + 1 END; done := 1
    ELSIF c = 10 THEN
      IF col > 0 THEN row := row + 1; col := 0
      ELSIF row > 0 THEN done := 1 END
    ELSIF c = ";" THEN
      IF col = 0 THEN done := 1 ELSE error := 3; done := 1 END
    ELSIF row >= 10 THEN error := 4; done := 1
    ELSIF col >= 10 THEN error := 4; done := 1
    ELSE
      tile := Levels.Tile(c);
      IF tile < 0 THEN error := 3; done := 1
      ELSE
        cell := (row + 1) * 12 + col + 1; ground[cell] := 0;
        IF tile = 1 THEN ground[cell] := 1 END;
        IF tile = 2 THEN ground[cell] := 2
        ELSIF tile = 5 THEN ground[cell] := 2; loaded := loaded + 1
        ELSIF tile = 6 THEN ground[cell] := 2 END;
        IF ground[cell] = 2 THEN pads := pads + 1 END;
        IF tile = 3 THEN cargo[cell] := 1 ELSIF tile = 5 THEN cargo[cell] := 1 END;
        crates := crates + cargo[cell];
        IF tile = 4 THEN player := cell; players := players + 1
        ELSIF tile = 6 THEN player := cell; players := players + 1 END;
        col := col + 1; IF col > width THEN width := col END
      END
    END
  END;
  IF error = 0 THEN
    IF players # 1 THEN error := 5
    ELSIF crates = 0 THEN error := 5
    ELSIF crates # pads THEN error := 5 END
  END;
  result := -error;
  IF error = 0 THEN
    Dock.Room(width * 16 + row); Dock.Goals(pads); Dock.Open();
    key := 0; result := 0;
    WHILE result = 0 DO
      step := 0;
      IF key = "W" THEN step := -12
      ELSIF key = "S" THEN step := 12
      ELSIF key = "A" THEN step := -1
      ELSIF key = "D" THEN step := 1 END;
      IF step # 0 THEN
        IF loaded < pads THEN
          target := player + step;
          IF ground[target] < 0 THEN Dock.Tone(1)
          ELSIF ground[target] = 1 THEN Dock.Tone(1)
          ELSIF cargo[target] = 0 THEN player := target
          ELSE
            beyond := target + step;
            IF ground[beyond] < 0 THEN Dock.Tone(1)
            ELSIF ground[beyond] = 1 THEN Dock.Tone(1)
            ELSIF cargo[beyond] = 1 THEN Dock.Tone(1)
            ELSE
              cargo[target] := 0; cargo[beyond] := 1; player := target;
              IF ground[target] = 2 THEN loaded := loaded - 1 END;
              IF ground[beyond] = 2 THEN loaded := loaded + 1 END;
              IF loaded = pads THEN Dock.Tone(3) ELSE Dock.Tone(2) END
            END
          END
        END
      END;
      Dock.Begin(); cell := 13; col := 0;
      WHILE cell < 131 DO
        tile := ground[cell];
        IF tile < 0 THEN tile := 7
        ELSIF cell = player THEN
          IF tile = 2 THEN tile := 6 ELSE tile := 4 END
        ELSIF cargo[cell] = 1 THEN
          IF tile = 2 THEN tile := 5 ELSE tile := 3 END
        END;
        Dock.Tile(tile);
        cell := cell + 1; col := col + 1;
        IF col = 10 THEN cell := cell + 2; col := 0 END
      END;
      Dock.Status(loaded); Dock.Present(); key := Dock.Key();
      IF key = "Q" THEN result := key
      ELSIF key = "R" THEN result := key
      ELSIF key = "N" THEN IF neighbours >= 2 THEN result := key END
      ELSIF key = "P" THEN
        IF neighbours = 1 THEN result := key ELSIF neighbours = 3 THEN result := key END
      END
    END;
    Dock.Close()
  END
  RETURN result
END Play;

PROCEDURE DefaultFile();
BEGIN
  Files.Name(0);
  Files.Name("/"); Files.Name("G"); Files.Name("A"); Files.Name("M"); Files.Name("E"); Files.Name("S");
  Files.Name("/"); Files.Name("F"); Files.Name("R"); Files.Name("E"); Files.Name("I");
  Files.Name("G"); Files.Name("H"); Files.Name("T"); Files.Name("/");
  Files.Name("L"); Files.Name("J"); Files.Name("H"); Files.Name(".");
  Files.Name("S"); Files.Name("O"); Files.Name("K")
END DefaultFile;

PROCEDURE Main();
VAR args, level, total, key, error, neighbours: INTEGER;
BEGIN
  level := 1; error := 0; args := Files.Args();
  IF args < 0 THEN error := 2
  ELSIF args > 2 THEN error := 1
  ELSIF args = 0 THEN DefaultFile()
  ELSE
    IF TextIn.NameArg(1) < 1 THEN error := 1 END;
    IF args = 2 THEN level := TextIn.NumberArg(2) END
  END;
  IF error = 0 THEN
    IF Files.Open() < 0 THEN error := 2
    ELSE
      total := Levels.Seek(0);
      IF total < 0 THEN error := 2
      ELSIF total = 0 THEN error := 6
      ELSIF level < 1 THEN error := 7
      ELSIF level > total THEN error := 7 END
    END
  END;
  key := 0;
  WHILE error = 0 DO
    IF key = "Q" THEN error := -1
    ELSE
      IF key = "N" THEN level := level + 1 ELSIF key = "P" THEN level := level - 1 END;
      IF Levels.Seek(level) # level THEN error := 2
      ELSE
        neighbours := 0;
        IF level > 1 THEN neighbours := 1 END;
        IF level < total THEN neighbours := neighbours + 2 END;
        Dock.Page(level); Dock.Pages(total);
        key := Play(neighbours);
        IF key < 0 THEN error := -key END
      END
    END
  END;
  IF error > 0 THEN Dock.Error(error) END
END Main;

BEGIN Main()
END Soko.
