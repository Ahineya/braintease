MODULE Levels;
IMPORT Files, TextIn, Dock;

(* Each named semicolon header begins a playable map. An unnamed header
   introduces the old Unix title card. Seek(0) counts the named maps.
   A successful seek leaves the stream immediately after the wanted header. *)
PROCEDURE Seek*(wanted: INTEGER): INTEGER;
VAR count, c, found: INTEGER;
BEGIN
  Files.Rewind(); count := 0; found := 0; c := TextIn.Get();
  WHILE c >= 0 DO
    IF c = ";" THEN
      c := TextIn.Get();
      WHILE c = " " DO c := TextIn.Get() END;
      IF c > 32 THEN
        IF count = 32767 THEN c := -2
        ELSE
          count := count + 1;
          IF count = wanted THEN
            Dock.Letter(0);
            WHILE c >= 32 DO Dock.Letter(c); c := TextIn.Get() END;
            found := 1
          END
        END
      END
    END;
    c := TextIn.SkipLine(c);
    IF found = 1 THEN
      IF c # -2 THEN c := -1 END
    ELSIF c = 10 THEN c := TextIn.Get() END
  END;
  IF c = -2 THEN count := -1
  ELSIF wanted > 0 THEN IF found = 0 THEN count := 0 END END
  RETURN count
END Seek;

(* The seven XSB cells, including a crate or player already on a goal. *)
PROCEDURE Tile*(c: INTEGER): INTEGER;
VAR t: INTEGER;
BEGIN
  t := -1;
  IF c = " " THEN t := 0
  ELSIF c = "#" THEN t := 1
  ELSIF c = "." THEN t := 2
  ELSIF c = "$" THEN t := 3
  ELSIF c = "@" THEN t := 4
  ELSIF c = "*" THEN t := 5
  ELSIF c = "+" THEN t := 6 END
  RETURN t
END Tile;

END Levels.
