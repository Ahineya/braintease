Welcome to Ripple II rOS!

Try these commands:
  APPS             Browse the program catalog. Space pages, Q leaves.
  NC               Open the two-panel file manager. Tab swaps panels; Q quits.
  RIFT ADD42.ASM   Edit the sample. Press i to type, Esc, F2 to save, q to quit.
  REDAS ADD42.ASM  Red Assembly. Make ADD42.RPO and ADD42.LST. ASM also works.
  TYPE ADD42.LST   See the instruction words alongside the source.
  LINK ADD42.RPO   Make ADD42.RXE. Type ADD42 to run it and return to DOS.
  DIR              List files on this disk.
  DIR \APPS        List the five program folders.
  PATH             Show the executable search path from C:\ROS.INI.
  HELLO            Run the hello-world program from any directory.
  SIERP            Draw a Sierpinski triangle.
  CUBE             Rotate a wireframe on the TEXT40 screen.
  DVUS             Play the two-block puzzle on the RGB screen.
  BF               Run the one-line Brainfuck interpreter.
  FORTH            Start Forth. Try 21 21 + . and then BYE.
  TAPE GET DEMO.RIT  Save the next cassette record to a new disk file.
  TYPE README.TXT  Display this text file again.
  EXIT             Stop rOS.

At the BF prompt, enter this program to print A:
++++++++[>++++++++<-]>+.

Escape returns from graphics and network programs to DOS.

  BASIC            Start guest-assembled AhiBasic. BYE returns to DOS.
  \BASIC\LOUT      Play the Rockwell paper-tape edition of Lights Out.
  \BASIC\SORT      Run the translated AhiBasic bubble sort.
  \BASIC\SHELF \APPS   Run a BASIC directory-listing script.
  CD \BASIC, then BUILD   Rebuild BASIC with its own BASIC script.
  TYPE \BASIC\GUIDE.TXT   Edit, run, save, or rebuild BASIC inside rOS.

  CD \OBERON, then BUILD and ANSWER   Compile Arith.Twice(21) and print 42.
  In \OBERON, BLDWALK then WALK       Try the Sokoban wall test. Q quits.
  In \GAMES\FREIGHT, BLDSOKO then SOKO       Play the 107 SokEvo disk puzzles.
  SOKO BAY01.SOK          Play the original two-crate room in \GAMES\FREIGHT.
  TYPE \OBERON\GUIDE.TXT   Edit the example or assemble the compiler.
  RIPPLE1 [FIRST42.RIT]    Ripple I monitor. G 0:4 loads a record; Q exits.
  CD \TAPES, then RIPPLE1 AHIBASIC.RIT LOUT.RIT /REC MYWORK.RIT
  G 0:4, then G 1:0200 boots Ripple I BASIC. LOAD reads Lights Out.
  SAVE records your listing. BYE and Q publish MYWORK.RIT on the DOS disk.
