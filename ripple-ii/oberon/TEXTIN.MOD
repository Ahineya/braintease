MODULE TextIn;
IMPORT Files, ObChar;

(* One logical newline for LF, CRLF or CR. EOF is -1, read errors are -2. *)
PROCEDURE Get*(): INTEGER;
VAR c: INTEGER;
BEGIN
  c := Files.Read();
  IF c = 13 THEN
    IF Files.Peek() = 10 THEN c := Files.Read() END;
    c := 10
  END
  RETURN c
END Get;

PROCEDURE InLine*(c: INTEGER): INTEGER;
VAR inside: INTEGER;
BEGIN
  inside := 0;
  IF c >= 0 THEN IF c # 10 THEN inside := 1 END END
  RETURN inside
END InLine;

PROCEDURE SkipLine*(first: INTEGER): INTEGER;
BEGIN
  WHILE InLine(first) = 1 DO first := Get() END
  RETURN first
END SkipLine;

PROCEDURE NameArg*(n: INTEGER): INTEGER;
VAR size, i: INTEGER;
BEGIN
  size := Files.Arg(n); i := 0; Files.Name(0);
  WHILE i < size DO Files.Name(Files.ArgByte(i)); i := i + 1 END
  RETURN size
END NameArg;

PROCEDURE NumberArg*(n: INTEGER): INTEGER;
VAR size, i, value, c: INTEGER;
BEGIN
  size := Files.Arg(n); i := 0; value := 0;
  IF size < 1 THEN value := -1 END;
  WHILE i < size DO
    c := Files.ArgByte(i);
    IF ObChar.Kind(c) # 1 THEN value := -1
    ELSIF value > 3276 THEN value := -1
    ELSIF value = 3276 THEN
      IF c > "7" THEN value := -1 ELSE value := value * 10 + (c - "0") END
    ELSE value := value * 10 + (c - "0") END;
    IF value < 0 THEN i := size ELSE i := i + 1 END
  END
  RETURN value
END NumberArg;

END TextIn.
