MODULE ObChar;

(* The scanner classifies ASCII before interning a name or reading a number.
   0 = punctuation or other byte, 1 = decimal digit, 2 = letter. *)
PROCEDURE Kind*(c: INTEGER): INTEGER;
VAR kind: INTEGER;
BEGIN
  kind := 0;
  IF c >= 97 THEN
    IF c <= 122 THEN kind := 2 END
  ELSIF c >= 65 THEN
    IF c <= 90 THEN kind := 2 END
  ELSIF c >= 48 THEN
    IF c <= 57 THEN kind := 1 END
  END
  RETURN kind
END Kind;

END ObChar.
