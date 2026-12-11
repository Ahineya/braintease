# Preface

Thank you for buying a Ripple Machine.

This is the FULL manual. It tells you how to switch the machine on, how to talk to it, what every instruction does, and how to make it print, draw, count, remember and look after several programs at once. At the back are tables, for when you know what you want and have forgotten the number.

You don't need to have owned a computer before, or to have programmed one. You do need to be comfortable with ordinary arithmetic, and to not mind being told that you are wrong by a machine that is usually right. If you have programmed before, you may find some of the early pages slow. Read them anyway. This machine has opinions, and it is better to hear them early.

### How to Use It

Keep the machine next to you. Nearly every page of this manual has a program on it, and each comes with the numbers to type in. Reading about a program tells you what it does. Typing it in tells you what it does when you leave out the fourth line, and that is how people learn.

Each chapter ends with some exercises. They are not marked. For a few of them, a little thought will be required.

### A Promise

Every program in this manual was typed into a Ripple Machine while the manual was being made, through the same keyboard you will use. The results we print are the results it gave, and the pictures are the pictures it drew. If yours does something else, compare the numbers carefully. It is nearly always the third one.

# Part I | Unboxing

A new computer is at its most mysterious in the first ten minutes. These chapters are about those ten minutes: what you have bought, where it came from, and what happens when you switch it on. The last one is about the second evening, when you switch it on again.

# 1 | What You Have Bought

@epigraph Do not be alarmed. It is supposed to do that. -- sticker on the inside of the box

## box | What Is in the Box

- one Ripple processor, sixteen bits wide, with thirty-two registers
- a FULL four banks of data memory, with {{bank}} cells in each
- two banks of code memory, with room for {{bank}} instructions in each
- a terminal, for reading and typing
- a text screen, forty columns by twenty-five, in sixteen colours
- a picture screen, in all the colours you are likely to need
- a disk
- a tape recorder, with one blank cassette
- a front panel, with forty-six lamps, three keys, three buttons and a switch
- a monitor, already installed
- this manual

If anything is missing, look under the cardboard.

The **monitor** in that list is not a screen. It is a program that lives in the machine and is there from the moment you switch it on. It lets you look into memory, change what you find, and set things running. You will be talking to it for most of this book.

## words | Five Words

You will meet these on every page, so here they are once, quickly. Each of them gets a proper explanation later.

| Word | What it means |
| --- | --- |
| **cell** | a place that holds one number, from 0 to 65,535 |
| **register** | a cell inside the processor, where the work is done |
| **bank** | {{bank}} cells, or {{bank}} instructions, all together |
| **offset** | how far into a bank something is |
| **address** | a bank and an offset, written like this: `1:0200` |

Addresses are written in **hexadecimal**, which is a way of counting that uses the letters A to F as extra digits. Chapter 5 explains it. Until then, treat them as names: `1:0200` is the place called one-two-hundred, and the monitor will always tell you which place you are in.

## family | A Short Family History

Most computers are designed by companies, for customers, to a budget. The Ripple Machine was designed in the summer of 2025, about forty-five years later than would have been sensible, by one person who had watched a video.

The video showed somebody playing Snake in a programming language that has eight symbols, no numbers, and a name we are unable to print on the box. A program in that language has one long tape of cells, and can only look at one of them. It can step to the next cell, or the one before. It can add one, or take one away. That is very nearly all. The designer watched the snake go round, and thought: *I can do better*.

The first attempt was seventy lines long. It was supposed to show how a processor might fetch an instruction and carry it out, using nothing but steps along a tape. It worked. The next morning its author looked at it, and had no idea how.

What followed is recorded in the laboratory notebook, and we quote it exactly:

| Date | Entry |
| --- | --- |
| 23 July 2025 | *basic stuff* |
| 4 August 2025 | *Somehow works* |
| 7 August 2025 | *cpu achieves turing-completeness* |
| 12 August 2025 | *The Great Migration To 32 Registers* |
| 14 August 2025 | *It works. Finally.* |

So it took fifteen days to get from an empty page to a complete processor. It was made of about nine hundred thousand symbols. Its instructions were named the Perfectly Engineered Non-standard Instruction Set, and the Institute has always insisted on using the name in full.

It had one fault. It was slow, because everything in it had to be reached by walking. So the designer built a second machine, which obeyed exactly the same instructions and did not have to walk anywhere, and used it to find out whether the first one was right. That second machine is the one you have bought.

The notebook then has no entries for almost a year. We don't know why, and neither does the designer, who returned in the following summer to find a computer on the desk and some difficulty in remembering how it did division.

The original is still at the Institute, and it still works. In October 2026 it was persuaded to show the opening picture of a well-known game about a bad day near Mars. The picture took about forty-two minutes to appear. Some days later it ran a small version of Unix, at which point it was felt that the prototype had made its point.

## inheritance | What It Inherited

You will notice, as you read, that the Ripple Machine does some things in its own way. People usually assume that there must be a reason. There always is, and it is nearly always the tape.

- **Cells hold sixteen bits, and no more.** On the original, the only way to empty a cell was to take one away from it until nothing was left. A larger cell would have held larger numbers, and taken longer to empty.
- **Memory is divided into banks.** To reach a distant cell, the original had to walk to it. Dividing the walk into stages made it bearable.
- **Code and data are kept apart.** Chapter 12 is about what that means, and about what can't go wrong because of it.
- **Instructions are laid out in an unusual order**, with a whole cell for each part. They were arranged for somebody passing by on foot.
- **LOAD and STORE will only take registers.** The original had one routine for fetching two registers and bringing them back, and used it for adding. It was a good routine. So LOAD uses it too, and to the machine a LOAD is simply an ADD that goes for a walk.
- **A bank has {{bank}} places**, and not some rounder number. This one has nothing to do with the tape. A picture 320 dots wide and 200 high has exactly {{bank}} dots, and the designer had a particular picture in mind.

None of this slows your machine down. It has kept the habits of a creature that had to walk everywhere, long after being given wheels. We find that rather likeable, and we hope that you will too.

## reading | How to Read This Manual

**Part II** is about the processor, and **Part III** about memory. Read them in order, at the machine. Everything after depends on them.

**Part IV** is the outside world: the terminal, the screens, the disk, the keyboard and the clock. You can take its chapters in almost any order, but the mailbox in Chapter 20 comes before the keys in Chapter 21.

**Part V** is the deep end. It is there when you want it.

**Part VI** is about working at the machine: finding mistakes, repairing programs, and keeping them overnight. You can read its first two chapters any time after Part III, and the sooner the better. The last one uses the disk, so read Chapter 19 first.

Programs are printed as a table. The left-hand columns are what you type, and the right-hand columns are what it means. `LI T0, 6` in this kind of lettering is something the machine would recognise, or something you would type.

> A note like this one is an extra thought. You can skip it and nothing will break.

>* A tip is something we wish we had been told.

>! A warning means that somebody has done it.

# 2 | Forty-Six Lamps

@epigraph The calculator alone would have sufficed. -- visitor to the Institute, correctly

## lamps | Switching It On

Switch on the machine. Every lamp on the front panel lights up, all forty-six of them, for a little under a second. Enjoy it, because it won't look so busy again. It does this so that you can tell a lamp that is off from a lamp that is dead.

Then nearly all of them go out, and this is left:

```panel | A Ripple Machine, freshly switched on
```
@expect code at=1:0000 cell=0 contents=0042

A computer with nothing in it has very little to say. But it is already telling you three things:

- **where you are**, in Bank and Offset, and by the lamp marked Code
- **which part of it you are looking at**, in Cell
- **what is there**, in Contents, the large ones

> If your Ripple Machine lives inside another computer, it may have come with a terminal and no panel. Nothing in the rest of the manual needs the panel, so you can go on to Chapter 3. We suggest that you read this one anyway, if only to find out what you were spared.

## reading-lamps | Reading the Lamps

The lamps in a row make a number. A lamp on its own can only say yes or no, so each one is worth twice as much as the lamp on its right. The last is worth 1, the one before it 2, then 4, then 8, then 16, and so on. To read the number, add up the ones that are lit.

In Contents you can see two. One is second from the right, so it is worth 2. The other is seventh from the right. Count along: 1, 2, 4, 8, 16, 32, 64. Together they make 66.

This way of writing numbers, with nothing but yes and no, is called **binary**. On paper we write 1 for a lamp that is lit and 0 for one that is dark. A single lamp is a **bit**. There are sixteen of them in a cell, and if all sixteen are lit, the number is 65,535, which is the largest that a cell can hold.

The brackets underneath put the lamps into groups of four. You can use them without doing any sums at all. A group of four can only look sixteen different ways, and each way has a name:

| Lamps | Name | Lamps | Name | Lamps | Name | Lamps | Name |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `0000` | `0` | `0100` | `4` | `1000` | `8` | `1100` | `C` |
| `0001` | `1` | `0101` | `5` | `1001` | `9` | `1101` | `D` |
| `0010` | `2` | `0110` | `6` | `1010` | `A` | `1110` | `E` |
| `0011` | `3` | `0111` | `7` | `1011` | `B` | `1111` | `F` |

So the groups in Contents say `0`, `0`, `4` and `2`. That is hexadecimal, the way this manual writes addresses, and `0042` is the same number as 66. Chapter 5 has more to say about it. For now, the table will do. After an evening or two you will stop looking at it.

What is this `0042`? It is an instruction, and it means "do nothing". Code memory is full of it when you switch on. Nobody has left a program in the machine for you to try, so the first one will have to be yours.

## three-keys | Three Keys

There are three keys: **0**, **1** and **Enter**. Everything you want to say to the machine, you say with those.

You press some zeros and ones, and then Enter. That is one **line**. While you are in the middle of a line, the lamp marked Entry is lit, and Contents shows what you have pressed so far, coming in from the right:

```panel | Halfway through a line
0 101
```
@expect entry contents=0005

A line starts with a command, which says what you want. Some of the commands are followed by a number. In this chapter we leave a space between the two, and print the command in another colour, but there is no space key. The machine knows where one ends and the other begins.

| You press | What happens |
| --- | --- |
| `0` *number* Enter | write the number here, and move on |
| `10` *number* Enter | go to that offset |
| `1100` *number* Enter | look at code, in that bank |
| `1101` *number* Enter | look at data, in that bank |
| `1110` Enter | run the program that begins here |
| `1111` Enter | continue the program that was stopped |
| Enter by itself | move on |

Notice that the thing you will do most, writing, has the shortest command. That is the last time this panel will try to make your life easier.

Let us go somewhere. Programs in this manual begin at offset `0200`. This is not two hundred, by the way. It is hexadecimal, and it is 512. If you went looking for two hundred in the lamps, you are in good company.

The table above turns `0200` into lamps: `0000 0010 0000 0000`. You can leave out the zeros at the front. So press `10`, the command for going to an offset, and then a 1 and nine zeros:

```panel | After Enter: we are at 0200
10 1000000000 ⏎
```
@expect code at=1:0200 cell=0 contents=0042

Two parts of the panel are telling you two different things:

- **Offset** says where you are. All its lamps were dark before. Now one is lit, in the second group, and that is the number you pressed.
- **Contents** says what the machine found there. It is `0042` again, the instruction that does nothing. You didn't put it there. Code memory was full of them when you switched on, and this is one of them.

> Until you press Enter, Contents shows everything you have pressed, and that includes the command. So on the way here you will see an extra lamp, which belongs to the `10`. Don't let it worry you.

## cells-of | Four Cells at a Time

An instruction is made of four cells. The first says what to do, and the other three say what to do it with. The Cell lamps show which of the four is in front of you: OP is the first, and then 1, 2 and 3.

When you write a number, the panel moves on to the next cell by itself. After cell 3, it goes on to OP in the next instruction. Let us write the number 14, which is `1110`. Press the command and the number, but leave Enter alone for a moment:

```panel | Fourteen, not written yet
0 1110
```
@continue
@expect code entry at=1:0200 cell=0 contents=000E

There is your number, in the last group of Contents. The `0` in front of it is the command, and doesn't light anything. This is the time to check that the lamps say what you meant.

Now press Enter. The 14 is written in OP, the Cell lamp moves on to 1, and Contents goes dark.

Nothing has been lost. The machine doesn't show you what you have written. It shows you what is in the *next* place, because that is where you are now, and there is a 0 there. This catches everybody once.

If you want to leave a cell as it is, press Enter by itself, and the panel moves on without changing anything. That is also how you read through a program to see what is there.

## first-forty-two | Twenty-One and Twenty-One

We are going to add 21 and 21. It takes three instructions:

| Place | What it says | OP | 1 | 2 | 3 |
| --- | --- | --- | --- | --- | --- |
| `0200` | put 21 in register `A0` | `1110` | `111` | `10101` | `0` |
| `0201` | add `A0` to itself, and put the answer in `RV0` | `1` | `101` | `111` | `111` |
| `0202` | stop, so that we can look | `11001` | `0` | `0` | `0` |

A register is a cell inside the processor. Each of them has a number: `A0` is 7, which is `111`, and `RV0` is 5, which is `101`. You will also find 21 in there, as 16 and 4 and 1.

You know everything that you need. Empty cells already hold 0, so for those just press Enter. If you have been trying things out here, and are not sure that they are empty, write a 0 in them instead:

```panel | The first sum
10 1000000000 ⏎             ; go to 0200
0 1110 ⏎ 0 111 ⏎ 0 10101 ⏎ ⏎ ; put 21 in A0
0 1 ⏎ 0 101 ⏎ 0 111 ⏎ 0 111 ⏎ ; add it to itself
0 11001 ⏎ ⏎ ⏎ ⏎             ; stop
10 1000000000 ⏎             ; back to 0200
1110 ⏎                      ; run
```
@presses 78
@expect code stopped at=1:0202 cell=0 contents=0019

The lamp marked Stopped is lit. The program ran, reached the third instruction, and stopped there, as it was told to. This took the machine a good deal less than a millionth of the time that it took you.

Where is the answer?

There isn't a command for looking at registers. But when a program stops, its registers are written down in data memory, in bank 3, one after another, beginning at `0100`. `RV0` is number 5, so it is at `0105`. We only have to go there and look:

```panel | The answer
1101 11 ⏎       ; data, bank 3
10 100000101 ⏎  ; offset 0105
```
@continue
@presses 97
@expect data stopped at=3:0105 cell=null contents=002A

Three lamps. They are worth 32, 8 and 2.

That is 42.

It took ninety-seven presses. You could have done this sum in your head, and faster. That is true of every first sum on every computer, and nobody has ever minded.

Before you go on, sit and look at them for a moment. Nobody typed that number in. You put a few instructions into an empty machine, one lamp at a time, and it worked out something that wasn't there before. Every program in the world is this, with more lamps.

## what | What?

Sooner or later the lamp marked **What?** will light. It means: *that was not possible, and nothing has happened.* Here, on a machine that has just been switched on, we have asked to look at code in bank 7. There are only two banks of code:

```panel | A misunderstanding
1100 111 ⏎
```
@expect code what at=1:0000

We are still where we were. The lamp goes out when you press the next key. It lights when

- you press Enter in the middle of a command
- the number is too large for a cell, or too large for an OP, which must be less than 256
- the place doesn't exist
- you ask it to run data
- you ask it to continue, or press STEP, which we are coming to, and nothing has been stopped.

It does not say which. The Institute has had letters about this.

There is no key for taking back a wrong bit, either. If you notice a mistake before you have pressed Enter, the way out is to make it worse. Press `1` seventeen times, and then Enter. No line that ends like that is possible, so you will get a What?, and nothing will have been changed.

If you notice it after Enter, then it has been written. Go back to the beginning of that instruction with `10`, press Enter by itself until you reach the cell, and write it again.

>* Press slowly and say the bits aloud. People will look at you, but people were going to look at you anyway.

## panel-buttons | Three Buttons

Below the keys are three buttons. They are not like the keys. They are connected straight to the machine, and they work whatever it is doing.

To see why that matters, here is a program that never ends. It is a single instruction, which says "go to this instruction":

```panel | A program that never ends
1100 1 ⏎                    ; we were looking at data: back to code, bank 1
10 1000000000 ⏎             ; go to 0200
0 10011 ⏎ 0 ⏎ 0 1 ⏎ 0 1000000000 ⏎ ; "go to bank 1, offset 0200"
10 1000000000 ⏎             ; back to 0200
1110 ⏎                      ; run
```
@continue The answer
@expect code run at=1:0200 contents=0013

This time we wrote the 0 in cell 1 ourselves, because there was still something there from the sum.

Run is lit, and will stay lit. While a program is running the three keys do nothing, so you can press Enter as much as you like.

**STOP** stops the program where it stands:

```panel | Saved by a button
STOP
```
@continue
@expect code stopped at=1:0200 contents=0013

The program doesn't know that this has happened. You could look around, or change something, and then press `1111` and Enter, and it would carry on.

**STEP** carries out one instruction of a stopped program, and stops again. It is the best way to find out what an instruction really does. In this program, it goes from `0200` to `0200`, which is at least easy to follow.

**RESET** is for when everything else has failed. A program can stop the whole machine, by accident or on purpose. The instruction for that is HALT, and its number is 0. After a HALT, every key you press gets a What?, and so do STOP and STEP. Press RESET, and the lamps all light up, as they did when you switched on, and you are back at `1:0000`.

RESET doesn't touch your program. It is still where you put it. Only switching off the machine makes it forget.

## panel-card | The Panel on One Page

Most significant lamp on the left. Zeros at the front of a number make no difference, and no number at all means 0.

| You press | What happens |
| --- | --- |
| `0` *number* Enter | write the number here, and move on |
| `10` *number* Enter | go to that offset, in this bank |
| `1100` *number* Enter | look at code, in that bank, at this offset |
| `1101` *number* Enter | look at data, in that bank, at this offset |
| `1110` Enter | run from here |
| `1111` Enter | continue the stopped program |
| Enter by itself | move on |
| STOP | stop the program that is running |
| STEP | carry out one instruction of a stopped program |
| RESET | wake the machine, and go to code `1:0000`. Memory is kept |

| Lamp | What it means |
| --- | --- |
| Code, Data | which kind of memory you are looking at |
| Entry | you are in the middle of a line |
| Run | a program is running |
| Stopped | a program has been stopped, and can be continued |
| What? | that was not possible, and nothing has happened |

The registers of a stopped program are in data bank 3, from `0100` to `011F`, in order.

## panel-exercises | Exercises

1. Light all sixteen Contents lamps. You don't need to write anything to memory.
2. Change the first sum so that it adds 33 and 33. What is the smallest number of presses, counting from just after a RESET? Which lamps does the answer light?
3. Enter the program that never ends, run it, stop it, and use STEP a few times. Then write something else over it and continue.
4. The commands are `0`, `10`, `1100`, `1101`, `1110` and `1111`. None of them is the beginning of another. What would go wrong if one were?
5. How many presses would it take to enter the longest program in this manual? Don't do it. Estimate.

# 3 | The Terminal Side

@epigraph I had not realised how tired my finger was. -- owner, on turning the switch

## switch | The Switch

There is one thing on the front panel that we have not mentioned. It is at the top, on the left, and it has two positions: PANEL and TERMINAL.

We thought it best not to bring it up before now.

> No panel? Then you have been on the right side all along. Go on to the monitor.

If the 42 is still in your lamps, or you feel like putting it back there, do this:

```panel | The other way
TERMINAL
> D 3:0105
```
@continue The answer
@expect dark

The lamps have gone out, and the keys have stopped working. And on the terminal, the machine has told you its name and is waiting for you to type. With letters. On a keyboard. With a Backspace.

It is the same machine, and it is in the same place. The panel was looking at `3:0105`, so the terminal is, too. We asked to see what was there, and it said `002A`, without making us count anything.

You can turn the switch back whenever you like, and both sides will always agree about where you are. Your programs don't care which way it points. They can use the terminal and the screens in either position.

The rest of this manual is written for the terminal. But it is worth remembering that you can do all of it from the panel. Everything in this book, the pictures and the interrupts and the two programs at once, could be put in with three keys. People used to do it. Some of them were even cheerful.

## on | The Monitor

Turn the switch to TERMINAL, if you haven't already, and press RESET, so that we all start from the same place. This is what you will see:

```session | The terminal, after a RESET
 ^RESET
```
@expect RIPPLE I  /  RESIDENT MONITOR
@expect NOP

> If your Ripple Machine lives inside another computer, as most of them do nowadays, you switch it on by starting the program `rvm/examples/riplix16/run.command`. Add `--visual` when you get to the pictures in Chapter 18.

That is the monitor, introducing itself. Ripple I is the full name of your machine. The "I" was added by somebody who hoped that there would be a II. The last line is the **prompt**. It is waiting for you to type something and press Return.

The prompt says where you are. `I` means that you are looking at instructions, and `1:0000` is the place: bank 1, offset 0000. Wherever you go, the prompt goes with you, so when you are lost, read it.

The two lines above the prompt show what is in that place, and the answer is NOP. That is the "do nothing" you met on the panel as `0042`. The number is still there, at the beginning of the line above, but now somebody is reading it for you.

## first-sum | The First Sum

We are going to add 21 and 21 again. The place set aside for your programs begins at `I 1:0200`, so go there, and type these numbers exactly as they are. `W` means write, and `G` means go. Don't worry about what the numbers mean. By Chapter 7 you will be able to read them:

```session | The first sum
I 1:0200
W E F 15
W 1 10 F F
W 12 10 0 0
W 14 0 4 3
G 1:0200
```
@expect *
@expect Returned to monitor.

The machine printed a star.

This may not be what you were hoping for, so let us explain. The program added 21 and 21, got 42, and sent 42 to the terminal. The terminal doesn't print numbers, it prints characters, and the character whose number is 42 happens to be the star. Chapter 15 has more to say about this.

Two things about the typing. After each `W`, the monitor moves on to the next place by itself, and shows you what is there, so you can type one line after another without saying where each of them goes. And you can leave out zeros at the front of a number, and zeros at the end of a line. The monitor fills in the rest.

> If you have come straight from the panel, the monitor will show you some other instructions along the way, and not NOPs. That is your program from Chapter 2, still in memory. You are writing over it.

>* If you got something other than a star, or nothing at all, look at what you typed. The next section shows you how.

## looking | Looking Around

Your program is still there. Go back to its beginning, and then press Return by itself a few times. Each time, the monitor moves on to the next place:

```session | Walking through a program
I 1:0200



```
@continue
@expect LI T0 0015
@expect STORE
@expect JALR R0 RAB RA

Every instruction is shown twice: first as the four numbers that the machine really holds, and then as words, for your benefit. `LI T0 0015` puts a number in a register called `T0`. The number is `0015`, which is 21. `ADD T1 T0 T0` adds it to itself, and leaves the answer in `T1`. The STORE prints it. The last one, with the forbidding name, is the way back to the monitor. You will get to know it as RET.

You have just read a program. The other seventy-odd in this manual are no different, only longer.

## changing | Changing Something

Now for the part that can't be done with a book. Let us change the program so that it adds a different number:

```session | Adding a different number
I 1:0200
W E F 21
G 1:0200
```
@continue
@expect B

`W E F 21` wrote a new instruction over the old one. `E` is the number for LI, `F` is register `T0`, and `21` is the number to load. We only wrote one line, and the other three stayed as they were.

But why B? Because these are hexadecimal numbers, where `21` means two sixteens and a one, which is 33. So the program added 33 and 33, and got 66, and the character whose number is 66 is B.

In hexadecimal, 66 is written `42`. We hope you will agree that getting 42 at last, by adding the wrong numbers, is exactly the sort of thing that happens with computers.

## own | Seeing the Answer

Stars and letters are all very well, but it would be nice to see the number. Here is the same sum again. This time it prints nothing, and stops instead. The first three lines are the program that you put in with the lamps. It took ninety-seven presses then:

```session | The same sum, with the answer showing
I 1:0200
W E 7 15
W 1 5 7 7
W 19
W 14 0 4 3
G 1:0200
REGS
C
```
@expect RV0=002A
@expect Returned to monitor.

The third instruction is BRK, "break", which stops the program and calls the monitor. While it is stopped you can look at anything you like.

`REGS` shows the thirty-two registers, so you don't have to go to bank 3 and look for them, although you still can. Find the one called `RV0`. It says `002A`, which is how 42 looks in hexadecimal: your program worked it out and left it there. The other registers hold whatever the last user left in them, and the last user was the monitor. They are not interesting, and you needn't worry about them.

`C`, for "continue", lets the program carry on. Its last instruction sends it back to the monitor, and that is the end.

Most programs in this manual end with a BRK, so you will be doing this a great deal: `G`, then `REGS`, then a moment of satisfaction.

## stepping | One Step at a Time

When a program is stopped, you can also let it carry out just one instruction and then look again. That is `S`, for "step". This time we have put the BRK at the beginning:

```session | Watching it work
I 1:0200
W 19
W E 7 15
W 1 5 7 7
W 14 0 4 3
G 1:0200
S
REGS
S
REGS
C
```
@expect A0=0015*
@expect RV0=002A*

After the first step, register `A0` holds `0015`. After the second, `RV0` holds `002A`. The monitor puts a star after each register that has just changed. `PC` gets one every time, because it says which instruction is next. These stars are not 42.

If you ever want to know what an instruction does, this is the way to find out. Type it in, put a BRK before it, and step. The machine is never wrong about itself.

## buttons | The Same Three Buttons

The buttons on the front panel work from this side as well. STEP does the same as typing `S`. Here is the program that never ends, again, and what it looks like from the terminal:

```session | A program that never ends
I 1:0200
W 13 0 1 200
G 1:0200 ^STOP
W 14 0 4 3
C
```
@expect STOP.
@expect Returned to monitor.

When you type `G`, nothing comes back. The machine is busy, and it will be busy for ever.

Then we pressed **STOP**. The program was stopped where it stood, as if it had met a BRK, and the monitor showed us where. Here we have written a different instruction over the endless one, and typed `C` to continue. The program ended at once. It never knew what it had been saved from.

You need **RESET** when a program has stopped the machine itself, monitor and all. This is what a HALT looks like:

```session | Stopping the whole machine
I 1:0200
W 0
G 1:0200 ^RESET
I 1:0200
```
@expect Warm RESET.
@expect HALT

RESET wakes the monitor, and puts everything that belongs to it back in order. Your program is still there, HALT and all. So press it whenever you like. The worst it can do is make you type `G` again.

> On an ordinary keyboard, STOP is Ctrl+] or F5, and RESET is F6. On some keyboards you have to hold down Fn as well.

Switching the machine off is another matter. Memory forgets everything when the power goes. Only the tape and the disk remember. The tape recorder is in the next chapter, and the disk has to wait until Chapter 19.

## mistakes-monitor | When It Doesn't Understand

You can't break anything by typing the wrong thing. If the monitor doesn't understand you, it says so, and stays where it was:

```session | Three misunderstandings
HELLO
B 7
I FA00
```
@expect Syntax?
@expect I banks 0-1

The second and third are more interesting. There is no bank 7, and `FA00` is one place past the end of a bank.

If you notice a mistake before you press Return, Backspace takes back one character, and Escape takes back the whole line. If you notice it afterwards, go back to the place with `I` or `D`, and write it again.

## card | The Monitor on One Page

Numbers are always in hexadecimal. Where you see *place*, you can give a bank and an offset, like `1:0200`, or just an offset, if you mean the bank you are in. Capitals or small letters, it doesn't mind.

| You type | What happens |
| --- | --- |
| `I` *place* | look at an instruction |
| `D` *place* | look at a data cell |
| Return | look at the next one |
| `B` *bank* | stay at this offset, but in another bank |
| `W` *numbers* | write here, and move on: four numbers for an instruction, one for a data cell |
| `G` *place* | run the program that begins there, or here if you don't say |
| `REGS` | show the registers of the stopped program |
| `S` | carry out one instruction, and stop again |
| `C` | continue |
| `PC` | go back to the place where the program stopped |
| `RESET` | the same as the button |
| `?` | a reminder of all this |
| `Q` | switch off |

## on-exercises | Exercises

1. Make the first sum print your initial. You will need its number, from Appendix F, and it has to be an even one. Why?
2. What is in `D 0:4`? Look several times.
3. Find out what `S` does to the endless program in this chapter. Where does the prompt go?
4. Write `BEEF` in a data cell and look at it. Nothing depends on this.

# 4 | The Tape Recorder

@epigraph This side up. The other side also. -- label on the cassette

## gone | The Second Evening

Yesterday you typed in a program, and it worked. Today you switched on the machine to show somebody, and it was gone.

We did say. Memory forgets everything when the power goes. But it's one thing to read that, and another to stand there with a visitor.

In the box there is a tape recorder, with one blank cassette. Plug it in. From now on, what you type in can stay typed in.

> If your Ripple Machine lives inside another computer, a cassette is a sound file there, and you choose it when you switch on. `run.command --record-tape "My first 42.wav"` puts in a new cassette, with RECORD already pressed. `run.command --tape "My first 42.wav"` puts in one that you made earlier, with PLAY already pressed. The buttons are keys: F8 is REWIND, F9 is PLAY, F10 is STOP and F11 is RECORD.

## deck | Who Does What

It is an ordinary recorder, with buttons for RECORD, PLAY, REWIND and STOP. It has one peculiarity. When you press RECORD or PLAY, nothing happens.

It is waiting for the machine. You decide *what* the recorder will do, and the machine decides *when*. When it is ready, it starts the motor, and when it has finished, it stops it again. So the tape never runs on without you, and you don't have to be quick.

On the other side, the monitor brings two small programs of its own:

| Place | What it does |
| --- | --- |
| `I 0:0003` | saves a piece of memory on the tape |
| `I 0:0004` | loads it back |

They are always there, even when you have just switched on and your own memory is empty. That turns out to be important, and Chapter 28 explains why.

## saving | Saving

Before you save something, you have to say what. There are four cells for that, beginning at `D 3:0080`:

| Cell | What goes in it |
| --- | --- |
| `3:0080` | 0 for a program, 1 for data |
| `3:0081` | which bank |
| `3:0082` | the offset where it begins |
| `3:0083` | how many: instructions for a program, cells for data |

Our program is the sum from the last two chapters. It is in code memory, in bank 1, it begins at `0200`, and it has three instructions. So we type it in again, for what we hope is the last time, put in the cassette, and press RECORD. Then we fill in the four cells, and run the program that saves:

```session | The first recording
I 1:0200
W E 7 15
W 1 5 7 7
W 19
 ^CASSETTE
 ^RECORD
D 3:80
W 0
W 1
W 200
W 3
G 0:3
```
@deck first-42
@expect Tape OK.

The tape moves for a little over two seconds, and stops, and the monitor says `Tape OK.` If it says anything else, there is a section about that at the end of the chapter.

Press STOP on the recorder, and write on the label what it is. You will not remember.

You can do the same from the front panel, of course. The panel can't say `Tape OK.`, so there you have to go and look. The result is left in `3:0084`, and `0000` means that all is well:

```panel | The same, the long way
CASSETTE                                    ; a new cassette
RECORD                                      ; on the recorder
1101 11 ⏎ 10 10000000 ⏎                     ; data, 3:0080
0 ⏎ 0 1 ⏎ 0 1000000000 ⏎ 0 11 ⏎             ; a program, bank 1, 0200, three instructions
1100 ⏎ 10 11 ⏎ 1110 ⏎                       ; code, 0:0003: run
1101 11 ⏎ 10 10000100 ⏎                     ; data, 3:0084: how did it go?
```
@continue The answer
@presses 169
@expect data at=3:0084 contents=0000

So you are hoping for no lamps at all in Contents. It's a strange way to celebrate, but there it is. If you press Enter, the next cell says how many instructions were saved: 3.

## loading | Loading

Now comes the part that takes a little courage. Switch off the machine.

Switch it on again and look for your program. It isn't there. Then rewind the tape, press PLAY, and run the program that loads:

```session | Back from nowhere
 ^POWER
I 1:0200
 ^REWIND
 ^PLAY
G 0:4
I 1:0200


G 1:0200
D 3:0105
```
@deck
@continue
@expect Tape OK.
@expect NOP
@expect LI A0 0015
@expect 002A

There it is: three instructions that were nowhere in the machine a moment ago. They did the sum, and the answer is still 42.

We didn't tell the machine where to put them. The tape did. The four numbers you typed in are recorded in front of the program, like the label on a parcel, so a program always goes back to the place it came from.

Loading a program doesn't run it. That is up to you.

From the front panel, loading takes sixteen presses: `1100` Enter, `10` `100` Enter, `1110` Enter. Entering the program by hand took rather more, as you may remember.

## hearing | What It Sounds Like

Turn up the volume on the recorder while it plays. This is the first sum:

@recording The first sum, all 2.4 seconds of it. The tall lines are ones and the short lines are zeros

> The recorder that comes with `run.command` works in silence. But the cassette is an ordinary sound file, so you can play it with anything that plays music.

It begins with one second of a steady high note. This is there so that the machine can find the beginning, and so that you can find the volume. Then comes the label, and then the program, with some extra numbers for checking.

There are only two notes. The high one is a 1 and the low one is a 0, and three hundred of them go by every second. So the recorder is playing your program to the machine, one lamp at a time, and it is a good deal quicker at it than you were.

It is still not *quick*. Most of the programs in this manual take between five and twenty seconds, and 256 instructions take a little over a minute. Saving a FULL bank would take nearly five hours. You will need a longer cassette.

## two | Two Programs on One Tape

The tape stays where it stopped, which is just after your program. If you record again without rewinding, the new recording goes after the old one. Let us change the 21 to a 20, and save that as well:

```session | Two programs, one after the other
I 1:0200
W E 7 14
 ^RECORD
G 0:3
 ^REWIND
 ^PLAY
G 0:4
G 1:0200
D 3:0105
G 0:4
G 1:0200
D 3:0105
```
@deck
@continue
@expect 002A
@expect 0028

We didn't fill in the four cells this time. Loading had already done it: they say what was on the last label. If you load a program, change it, and want to save it again, everything is ready.

Then we rewound, and loaded twice. The first time we got the first program, and 42. The second time we got the second one, and `0028`, which is 40.

The tape has no list of what is on it. The recorder has a counter, and you have a pencil. Use both.

>! A recording goes over whatever was there before. If you rewind and then record, the new program lands on top of the first one, and if it is longer, on the beginning of the second as well. When a cassette holds something you can't bear to lose, break off the little tab at the back. The recorder will then refuse, however nicely you ask.

> Inside another computer, a cassette that you put in with `--tape` can only be played, as if its tab were broken off. To add something to it on another evening, use `run.command --append-tape "My first 42.wav"`. The tape is then already at the end of what you have, with RECORD pressed.

## tape-trouble | When It Doesn't Work

Nothing here can hurt your machine. If something is wrong, the tape stops, and the monitor gives you a number. It is the same number that is left in `3:0084`, for people at the front panel. Here are the three mistakes that everybody makes. We forgot the cassette. Then we forgot to press PLAY. Then we tried to load from a tape with nothing on it:

```session | Three ways to load nothing
G 0:4
 ^CASSETTE
G 0:4
 ^PLAY
G 0:4
```
@deck
@expect Tape error 000B.
@expect Tape error 000C.
@expect Tape error 000E.

| Number | What it means |
| --- | --- |
| `0001` | there is no recorder |
| `000A` | the recorder itself failed |
| `000B` | there is no cassette in it |
| `000C` | the wrong button is pressed, or none |
| `000D` | the tab has been broken off |
| `000E` | the tape has come to an end |
| `000F` | that was not one of the two notes |
| `0010` | this is not the beginning of a recording, or a piece is missing |
| `0011` | it was heard, but the sums don't agree |
| `0012` | it won't fit there, or there is nothing to save |
| `FFFF` | it is not finished, or was interrupted. You will only see this one in `3:0084` |

The numbers are checked as they arrive, sixteen instructions at a time, and nothing is put in memory until its sums agree. So if the tape is damaged in the middle, the beginning of your program is there and can be trusted. `3:0085` tells you how much of it arrived.

If you get `000F` or `0010`, you have probably started in the middle of something. Rewind and try again.

STOP and RESET on the front panel stop the tape as well. If you stop in the middle of a recording, that recording is spoiled. Go back to where it began, and make it again.

> You can save programs from bank 1, except the very last place, and data from banks 1 and 2. The rest belongs to the monitor, and it would rather you didn't load things on top of it.

## tape-exercises | Exercises

1. Load the first sum using only the front panel.
2. Put your name in `D 1:0000`, one character in each cell, and save it. How many cells is it? Switch off, and get it back.
3. What happens if you press PLAY in the middle of the first recording, and then load?
4. Save the same program twice in a row, on purpose. Why might that be a good idea?
5. Play the cassette to somebody who doesn't know what it is. Ask them what they think it says.

# Part II | The Processor

Somewhere inside your Ripple Machine is the part that does the work. It knows about forty instructions, most of them very small, and it has never once been in a hurry to explain itself. These six chapters do the explaining.

We start with the numbers the processor works on, then meet its thirty-two registers, take an instruction apart, and put a few dozen of them back together into programs. By the end you will have written a recursive one, and you will have translated some of them into numbers by hand, with a pencil. It is slower than any other way of programming and there is no better way to find out what a computer is.

# 5 | Numbers in Sixteen Bits

@epigraph The machine holds no opinion about whether your number is negative. -- from the warranty card

## cells | One Size Fits All

Everything the Ripple Machine stores, it stores in **cells**. A cell is sixteen bits wide, which means it holds a whole number from 0 to 65,535. Memory is made of cells. A register is a cell that lives inside the processor. A letter typed at the keyboard arrives in a cell, and so does a pixel.

If you have met other computers, you may be looking for the byte. There isn't one. The machine cannot fetch half a cell, and it has no instructions for anything smaller or larger. When you store the letter `A`, which is the number 65, you use a whole cell for it and the upper half sits empty. This is wasteful, and it removes an entire category of mistakes, and on balance you will come to like it.

## hex | Counting to F

Sixteen bits are awkward to write down. In binary, the number 48,879 is `1011111011101111`, which is accurate and unreadable. In decimal it is readable, but you can't see the bits any more. So this manual, like every manual of its kind, uses **hexadecimal**: base sixteen, with the letters `A` to `F` standing for ten to fifteen.

| Decimal | Binary | Hex | Decimal | Binary | Hex |
| --- | --- | --- | --- | --- | --- |
| 0 | `0000` | `0` | 8 | `1000` | `8` |
| 1 | `0001` | `1` | 9 | `1001` | `9` |
| 2 | `0010` | `2` | 10 | `1010` | `A` |
| 3 | `0011` | `3` | 11 | `1011` | `B` |
| 4 | `0100` | `4` | 12 | `1100` | `C` |
| 5 | `0101` | `5` | 13 | `1101` | `D` |
| 6 | `0110` | `6` | 14 | `1110` | `E` |
| 7 | `0111` | `7` | 15 | `1111` | `F` |

One hex digit is exactly four bits, so a cell is exactly four hex digits. That is the whole reason anybody uses it. Cut `1011111011101111` into fours, look up each piece, and you get `BEEF`. No arithmetic was needed, and generations of programmers have been unreasonably pleased by that particular number.

To turn hex into decimal, remember that each digit is worth sixteen times the one to its right: 4096, 256, 16 and 1. So `002A` is two sixteens and a ten, which is 42.

When we show the contents of a cell, we always write all four digits: `002A`. Inside an instruction, where a hex number could be mistaken for a decimal one, we put `0x` in front: `0x2A`. A number with no `0x` is decimal. `10` is ten, and `0x10` is sixteen, and everybody mixes them up exactly once a week.

## wrapping | Falling Off the End

What happens when you add one to 65,535? There is no room for a seventeenth bit, so the machine keeps the sixteen it has, and they are all zero:

```asm | Off one end, and off the other
        LI   T0, 65535    ; put the largest number there is in register T0
        ADDI T0, T0, 1    ; add one to it
        LI   T1, 0        ; put the smallest number there is in T1
        ADDI T1, T1, -1   ; take one away from it
        BRK               ; stop
```
@after T0=0 T1=65535

You have not been introduced to these instructions yet. Read the right-hand column and trust it for now. Every listing in this manual has a comment on every line, because a program at this level says *how* and never says *why*.

The last one is BRK, which you met in Chapter 3. Type `REGS` when the program stops, and you will see all the registers exactly as it left them. The table under each listing, called *After the run*, shows the ones worth looking at.

This is called **wrapping**, and it works like the mileage counter in a car: after all nines come all zeros, and if you drive backwards from zero you get all nines. The machine does not stop or complain, and it does not leave a note. If a result might not fit, checking is your job. Chapter 8 shows how to notice, and how to use two cells for numbers that need them.

## negative | Below Zero

Look at `T1` in the table above. Zero minus one gave 65,535, or `FFFF`. The last column says −1. Both are right.

Here is the idea. If adding 1 to `FFFF` gives zero, then `FFFF` is behaving exactly as −1 should. So let us agree to call it −1. In the same way `FFFE` is −2, `FFFD` is −3, and so on down. Nothing in the machine has changed. We have only decided to read the upper half of the numbers differently:

| Cell | Read as unsigned | Read as signed |
| --- | --- | --- |
| `0000` | 0 | 0 |
| `0001` | 1 | 1 |
| `7FFF` | 32767 | 32767 |
| `8000` | 32768 | −32768 |
| `FFFE` | 65534 | −2 |
| `FFFF` | 65535 | −1 |

If the first hex digit is 8 or more, the number is negative when read as signed. To find the negative of a number by hand, flip every bit and add one. Seven is `0007`. Flipped it is `FFF8`, and adding one gives `FFF9`, so `FFF9` is −7. Do the same to `FFF9` and you get `0007` back, which is reassuring.

>! There is one number this does not work for. Negate `8000` and you get `8000`. There is a −32,768 but no +32,768, so it has nowhere to go. It will not trouble you often, and it will not warn you when it does.

## readings | Who Cares About the Sign?

The same cell can be 65,535 or −1, so which is it? The machine does not know. It isn't written down anywhere. What matters is which instruction you use to look at it.

Most instructions never need to know. Adding, subtracting and multiplying produce the same sixteen bits whichever way you read them:

```asm | Minus three, times five
        LI   T0, -3       ; the cell FFFD
        MULI T1, T0, 5    ; 65533 times 5, or minus 3 times 5
        BRK               ; stop
```
@after T0=-3 T1=-15

As far as the processor was concerned, it multiplied 65,533 by 5 and threw away what did not fit. What was left happens to be −15. It always will be.

A few instructions do have to pick a side, and they are worth learning as a list, because every one of them is a place where a program can go quietly wrong:

| Instruction | Reads its numbers as |
| --- | --- |
| `SLT`, `BLT`, `BGE` (comparing) | signed |
| `SLTU` (comparing) | unsigned |
| `DIV`, `DIVI`, `MOD`, `MODI` | unsigned |
| `SRL`, `SRLI` (shifting right) | unsigned |
| Everything else | does not care |

## numbers-exercises | Exercises

1. Write 255, 256 and 4,096 in hex. Then write `00FF`, `0100` and `1000` in decimal, and notice that you need not have bothered.
2. What is −100 as a cell? Work it out with the flip-and-add-one rule, then check that adding 100 to it gives zero.
3. A cell holds `C000`. What is it as an unsigned number, and as a signed one? What do the two answers add up to if you ignore the minus sign, and why?
4. What is 40,000 + 40,000 on this machine? Work it out on paper both ways, as 40,000 + 40,000 − 65,536 and in hex.

# 6 | Thirty-Two Registers

@epigraph Register R0 is guaranteed for life to contain nothing. I have approved the expense. -- Morticia Ledger, Chief Financial Officer

## registers | On the Workbench

Memory is the warehouse. The **registers** are the workbench: thirty-two cells inside the processor itself, where all the work gets done. The machine cannot add two numbers that are in memory. It can only add two numbers that are in registers, so a program spends its life carrying things to the bench, doing something to them, and carrying them back.

The registers are numbered `R0` to `R31`. They also have names:

| Number | Name | What it is for |
| --- | --- | --- |
| `R0` | `R0` | Always zero |
| `R1` | `PC` | Program counter: the address of the current instruction |
| `R2` | `PCB` | Program counter bank: which bank that address is in |
| `R3` | `RA` | Return address: the way back from a subroutine |
| `R4` | `RAB` | Return address bank: which bank the way back is in |
| `R5`, `R6` | `RV0`, `RV1` | Return values: what a subroutine hands back |
| `R7` to `R10` | `A0` to `A3` | Arguments: what you hand to a subroutine |
| `R11` to `R14` | `X0` to `X3` | One whole instruction, when copying code |
| `R15` to `R22` | `T0` to `T7` | Temporaries: scribble on these freely |
| `R23` to `R26` | `S0` to `S3` | Saved: put them back the way you found them |
| `R27` | `SC` | Scratch |
| `R28` | `SB` | Stack bank |
| `R29` | `SP` | Stack pointer |
| `R30` | `FP` | Frame pointer |
| `R31` | `GP` | Global bank |

Always use the names. The machine only ever sees the numbers, and you are not the machine. `ADD R17, R15, R16` and `ADD T2, T0, T1` are the same instruction, but only one of them tells you that nobody will mind if the answer gets overwritten.

## law | Law and Manners

Some of those descriptions are laws, built into the processor. Others are only good manners. It is useful to know which is which, because you can break manners if you have a reason.

**The laws.** `R0` is always zero. `PC` and `PCB` always say where the machine is. When you call a subroutine, the bank you came from always goes into `RAB`. When you copy an instruction between code memory and the registers, it always travels in `X0` to `X3`, as Chapter 13 explains. And when the processor is interrupted, which it won't be until Chapter 22, it can switch `SB`, `SP` and `FP` to a spare stack.

**The manners.** Everything else. The processor does not know that `A0` is an argument or that `S2` is meant to be saved. You could keep your return values in `T5` and your temporaries in `GP` and the machine would not say a word. The next person to read the program would, and in a month the next person is you.

For ordinary work, use `T0` to `T7` first. This manual does.

## zero | The Register That Says No

`R0` is the strangest register and one of the most useful. Reading it always gives zero. Writing to it is allowed, and does nothing:

```asm | Things to do with nothing
        LI   R0, 99       ; try to put 99 in R0
        ADD  T0, R0, R0   ; T0 becomes whatever is in R0
        LI   T1, 1234     ; an ordinary number
        ADD  T2, T1, R0   ; add zero to it: this copies T1 into T2
        SUB  T3, R0, T1   ; take it away from zero: this negates it
        BRK               ; stop
```
@after T0=0 T1=1234 T2=1234 T3=-1234

It seems extravagant to spend one register in thirty-two on a number everybody already knows. But look at what it saves. The machine has no instruction for copying a register, because adding zero does that. It has no instruction for changing a sign, because subtracting from zero does that. It has no "jump if zero", because comparing with `R0` does that. One useless register replaces half a dozen instructions.

Copying is so common that it gets a shorthand. When this manual writes `MOVE T2, T1`, it means `ADD T2, T1, R0`. There is no MOVE instruction in the machine. There are five of these shorthands altogether, and we will point out each one as it turns up.

## pc | You Are Here

The **program counter**, `PC`, holds the address of the instruction being carried out. Because it is an ordinary register number, an ordinary instruction can read it:

```asm | A program that knows where it is
        NOP               ; do nothing, at 0200
        NOP               ; do nothing again, at 0201
        MOVE T0, PC       ; ask for our own address
        BRK               ; stop
```
@after T0=0x0202

The first instruction is at `0200`, the MOVE is two further on, and so the answer is `0202`. You could have predicted that from the monitor's prompt, and the program worked it out by itself. Type the same four instructions in at `1:0300` and it will say `0302`. Chapter 10 does something useful with that.

>! You can also *write* to `PC` with an ordinary instruction, and you should not. The machine puts your number in `PC`, finishes the instruction, and then moves on to the next address as it always does, so you land one past the place you asked for. There are proper instructions for jumping. Chapters 9 and 10 are about them.

## poweron | What Is in Them at First?

A program should not assume anything about a register it has not set itself, apart from `R0`. Perhaps it holds zero. More likely it holds whatever the last program left there, and the last program was the monitor, which is always busy with something. If you need a zero in `T1`, the instruction `LI T1, 0` costs almost nothing, and an afternoon spent looking for the place you left it out costs an afternoon.

## registers-exercises | Exercises

1. What does `SUB T0, T0, T0` do? Find two more single instructions that leave the same result.
2. What does `ADD R0, T0, T1` do? Is there any reason to write it?
3. Swap `T0` and `T1` using `T2` as a spare. Then look up XOR in Chapter 8 and do it without a spare.

# 7 | Anatomy of an Instruction

@epigraph Nothing in this machine is hidden. It is merely very small. -- engraved inside the lid

## four | Four Cells

Every instruction of the Ripple Machine is made of exactly four cells:

```text
opcode   1st operand   2nd operand   3rd operand
 000A       000F          000F          0001
```

The **opcode** is a number that says what to do. The three **operands** say what to do it to. There are no short instructions and no long ones. An instruction that needs only one operand still has three, and the spare ones are ignored.

The example above reads: opcode `000A`, which is ADDI; first operand `000F`, which is register 15, also known as `T0`; second operand `000F`, the same register again; third operand `0001`, the number one. In other words, `ADDI T0, T0, 1`: add one to `T0` and put the result in `T0`.

Programs live in their own memory, separate from data, and there each *address* holds one complete instruction. `1:0200` is the first instruction of your program, all four cells of it, and `1:0201` is the second. You never have to multiply by four, and you can't land in the middle of an instruction. Chapter 12 says more about the two memories.

## shapes | What the Operands Mean

An operand is a cell, and a cell is just a number. Whether it is the number *of a register* or a number *in its own right* depends on the instruction. A number in its own right is called an **immediate**, because it is right there.

| Shape | 1st | 2nd | 3rd | For example |
| --- | --- | --- | --- | --- |
| Three registers | result | register | register | `ADD T2, T0, T1` |
| Two registers and a number | result | register | number | `ADDI T2, T0, 5` |
| Load a number | result | number | ignored | `LI T0, 42` |
| Read memory | result | bank register | address register | `LOAD T0, SB, SP` |
| Write memory | register to store | bank register | address register | `STORE T0, SB, SP` |
| Branch | register | register | distance | `BNE T0, R0, -2` |
| Jump and link | where to keep the way back | bank number | address number | `JAL RA, 0, 12` |
| Jump by register | where to keep the way back | bank register | address register | `JALR R0, RAB, RA` |
| On its own | ignored | ignored | ignored | `HALT` |

The result always comes first, as if you had written `T2 = T0 + T1`. The exception is STORE, which has no result, and puts the thing being stored in the first place instead.

The last letter is a useful clue. ADD works on registers. ADDI is "add immediate". The same goes for MUL and MULI, AND and ANDI, and the rest.

## byhand | Assembling by Hand

The words are for you. The machine needs the numbers. Turning one into the other is called **assembling**, and for a small program all it takes is this table, the register table from Chapter 6, and a pencil.

| Code | Name | Code | Name | Code | Name | Code | Name |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `00` | `HALT` | `0A` | `ADDI` | `14` | `JALR` | `1E` | `DIVI` |
| `01` | `ADD` | `0B` | `ANDI` | `15` | `BEQ` | `1F` | `MODI` |
| `02` | `SUB` | `0C` | `ORI` | `16` | `BNE` | `20` | `LOADC` |
| `03` | `AND` | `0D` | `XORI` | `17` | `BLT` | `21` | `STORC` |
| `04` | `OR` | `0E` | `LI` | `18` | `BGE` | `22` | `IRET` |
| `05` | `XOR` | `0F` | `SLLI` | `19` | `BRK` | `23` | `CSRR` |
| `06` | `SLL` | `10` | `SRLI` | `1A` | `MUL` | `24` | `CSRW` |
| `07` | `SRL` | `11` | `LOAD` | `1B` | `DIV` | `25` | `SYSCALL` |
| `08` | `SLT` | `12` | `STORE` | `1C` | `MOD` | `26` | `ENTERU` |
| `09` | `SLTU` | `13` | `JAL` | `1D` | `MULI` | `42` | `NOP` |

NOP lives at `42`, a long way from its neighbours. Somebody was evidently fond of the number.

Let us assemble `MUL T2, T0, T1`. MUL is `1A`. `T2` is register 17, which is `11` in hex. `T0` is register 15, or `0F`, and `T1` is register 16, or `10`. Written as four cells, that is `001A 0011 000F 0010`. Here is the whole program around it, with the numbers on the left where the machine wants them:

```asm | Six times seven, assembled
        LI  T0, 6         ; six
        LI  T1, 7         ; seven
        MUL T2, T0, T1    ; multiplied together
        BRK               ; stop, and look
        RET               ; go back to the monitor
```
@sheet
@returns
@after T2=42

We will call this layout a **coding sheet**. The left-hand side is what goes into the machine, and the right-hand side is what you meant. Fill in the right side first, always.

To try it, select `I 1:0200` at the monitor and type each row after a `W`. You can leave out zeros at the front of a number, and at the end of a row:

```text
[I 1:0200] W E F 6
[I 1:0201] W E 10 7
[I 1:0202] W 1A 11 F 10
[I 1:0203] W 19
[I 1:0204] W 14 0 4 3
[I 1:0205] G 1:0200
```

The program stops at the BRK. `REGS` shows `T2=002A`, which is 42. Then type `C`, for "continue", and the RET takes you back to the monitor.

Most of the listings in this manual have their cells in a single column, to save space. They are the same four numbers, and you can type in anything in the book. There is a blank sheet at the back of the manual, and you have our permission to photocopy it.

>* Write the register numbers in hex from the start. `T0` is `0F`, `A0` is `07`, `S0` is `17`. After a page or two you will know the common ones the way you know your own telephone number.

## backwards | Reading It Backwards

It works in the other direction too. Suppose you find this in code memory:

```text
000A 000F 000F FFFF
```

`0A` is ADDI. The result goes to `0F`, which is `T0`. The second operand is `T0` again. The third is `FFFF`, which as a signed number is −1. So this is `ADDI T0, T0, -1`: take one away from `T0`. The machine has no "subtract immediate" instruction, and now you can see why it never needed one.

Adding one and taking one away are so common that they are our second and third shorthands: `INC T0` means `ADDI T0, T0, 1`, and `DEC T0` means `ADDI T0, T0, -1`.

>! The processor does not check your spelling. If an operand should be a register and you write a number above 31, you get no error: most instructions simply do nothing and move on. An unknown *opcode* does stop the machine, which is much kinder.

## cycle | The Beat

For as long as it is running, the processor repeats three steps:

1. **Fetch** the instruction at the address in `PC`.
2. **Carry it out.**
3. **Move on** by adding one to `PC`, unless the instruction was a jump or a branch that has already chosen the next address.

That is all. It doesn't look ahead, and it doesn't know where your program ends. After the last instruction you wrote, it will cheerfully fetch whatever comes next. So a program needs an ending, and there are three to choose from:

- **BRK** stops the program where you can look at it, and gives you back the monitor. Use it when you want to see what happened. Nearly every program in this manual ends this way.
- **RET** goes back to whoever called. `G` calls your program, so RET takes you back to the monitor. It works as long as the program has not lost its way back, which is a story for Chapter 10.
- **HALT** stops the whole machine, monitor and all. Only the RESET button will wake it. Use it when you mean it.

## anatomy-exercises | Exercises

1. Assemble `LI A0, 100`, `SUB T3, A0, T0` and `BRK` by hand.
2. What does `0004 0011 000F 0000` do? There is a name for that in Chapter 6, although the shorthand there uses a different opcode.
3. HALT is `0000 0000 0000 0000`. What does that suggest the machine will do if it wanders into an area that has been filled with zeros? Is it a good choice?
4. Change the program in this chapter to compute 12 × 12. How many cells do you have to change?

# 8 | Arithmetic and Logic

@epigraph Division by zero is not covered, but neither is it punished. -- from the warranty card

## sums | Sums

Five operations, each in two versions:

| Registers | With a number | Result |
| --- | --- | --- |
| `ADD d, a, b` | `ADDI d, a, n` | a + b |
| `SUB d, a, b` | use `ADDI` with −n | a − b |
| `MUL d, a, b` | `MULI d, a, n` | a × b |
| `DIV d, a, b` | `DIVI d, a, n` | a ÷ b, whole part only |
| `MOD d, a, b` | `MODI d, a, n` | what is left over from a ÷ b |

DIV and MOD make a good pair. Here they turn 50,000 seconds into hours, minutes and seconds:

```asm | What time is 50,000 seconds?
        LI   T0, 50000    ; seconds since midnight
        DIVI T1, T0, 3600 ; whole hours
        MODI T0, T0, 3600 ; the seconds that did not make an hour
        DIVI T2, T0, 60   ; whole minutes
        MODI T3, T0, 60   ; the seconds that did not make a minute
        BRK               ; stop
```
@after T1=13 T2=53 T3=20

It is 13:53:20. Notice that `T0` appears both as a source and as the result of the third line. That is fine. The processor reads everything it needs before it writes anything.

Addition, subtraction and multiplication wrap, as Chapter 5 promised. Multiplication wraps soonest: 300 × 300 is 90,000, and the machine will tell you 24,464.

## wide | When One Cell Is Not Enough

To handle bigger numbers, use two cells: a low one and a high one, where the high one counts in units of 65,536. Adding two of these is the sum you learned at school. Add the low parts, and if they overflow, carry one into the high parts.

Many processors keep a carry in a special place called a flag. This one has no flags at all. But you can always tell whether an addition wrapped, because the result is *smaller* than what you started with. SLTU, "set if less than, unsigned", asks exactly that question and answers 1 or 0, which is just what a carry should be:

```asm | 100,000 + 100,000
        LI   A0, 34464    ; first number, low cell
        LI   A1, 1        ; first number, high cell: 65536 + 34464 = 100000
        LI   A2, 34464    ; second number, low cell
        LI   A3, 1        ; second number, high cell
        ADD  RV0, A0, A2  ; add the low cells; this wraps
        SLTU T0, RV0, A0  ; smaller than it was? then carry 1
        ADD  RV1, A1, A3  ; add the high cells
        ADD  RV1, RV1, T0 ; and the carry
        BRK               ; stop
```
@after RV0=3392 RV1=3

Three times 65,536, plus 3,392, is 200,000. Four instructions did the adding, and the same four will work for any pair of numbers up to four billion.

## division | Division, and Its Two Surprises

The first surprise is dividing by zero. Most computers treat it as an emergency. The Ripple Machine says the answer is zero, for DIV and for MOD, and carries on. If that would spoil your calculation, look at the divisor before you divide.

The second surprise catches everybody. DIV and MOD read their numbers as **unsigned**:

```asm | Minus seven, divided by two, allegedly
        LI   T0, -7       ; the cell FFF9
        DIVI T1, T0, 2    ; divide by two
        MODI T2, T0, 2    ; and the remainder
        DIV  T3, T0, R0   ; while we are here, divide by zero
        BRK               ; stop
```
@after T0=-7 T1=32764 T2=1 T3=0

The machine saw 65,529, halved it, and got 32,764 remainder 1. It is the correct answer to a question you did not mean to ask. If negative numbers are possible, you need signed division, and you have to build it. We need one more tool first.

## logic | Logic

These instructions treat a cell as sixteen separate bits, and work on each one by itself:

| Registers | With a number | Each bit of the result is 1 when |
| --- | --- | --- |
| `AND d, a, b` | `ANDI d, a, n` | both bits are 1 |
| `OR d, a, b` | `ORI d, a, n` | at least one bit is 1 |
| `XOR d, a, b` | `XORI d, a, n` | the bits are different |

In practice, AND *keeps* the bits you name and clears the rest, OR *sets* bits, and XOR *flips* them. There is no NOT instruction, because flipping every bit is `XORI d, a, 0xFFFF`.

## shifts | Shifts

Shifting slides all the bits along, and fills the gap with zeros:

| Registers | With a number | Result |
| --- | --- | --- |
| `SLL d, a, b` | `SLLI d, a, n` | a shifted left; each step doubles it |
| `SRL d, a, b` | `SRLI d, a, n` | a shifted right; each step halves it |

Shifts and logic together let you pack small things into one cell. A letter needs only the lower half, so two letters fit:

```asm | Two letters in one cell
        LI   T0, 0x52     ; the letter R
        LI   T1, 0x4D     ; the letter M
        SLLI T2, T0, 8    ; slide the R into the upper half
        OR   T2, T2, T1   ; drop the M into the lower half
        SRLI T3, T2, 8    ; unpack: slide the upper half back down
        ANDI T4, T2, 0xFF ; unpack: keep only the lower half
        BRK               ; stop
```
@after T2=0x524D T3=0x52 T4=0x4D

Two things to watch. First, only the lowest four bits of the distance are used, so you can shift by 0 to 15. Ask for 16 and you get 0, and the number comes back exactly as it was. Second, shifting right always brings in zeros, even when the number was meant to be negative. Like division, it has no manners about signs.

## signed-division | Building Signed Division

Now we can divide −7 by 2 properly. The plan is the one you would use on paper: forget the signs, divide, and put the sign back afterwards.

The trick is in forgetting the sign without having to make a decision. Make a **mask** that is `0000` if the number is positive and `FFFF` if it is negative. Then XOR with the mask and subtract the mask. With `0000`, neither step does anything. With `FFFF`, the XOR flips every bit, and subtracting −1 adds one. Flip and add one: that is how you negate a number, from Chapter 5.

```asm | Minus seven, divided by two, properly
        LI   A0, -7       ; the number to divide
        LI   A1, 2        ; what to divide it by
        SLT  T0, A0, R0   ; 1 if the first number is negative
        SUB  T0, R0, T0   ; its mask: 0000 or FFFF
        SLT  T1, A1, R0   ; 1 if the second number is negative
        SUB  T1, R0, T1   ; its mask
        XOR  T2, A0, T0   ; flip the first number if it is negative...
        SUB  T2, T2, T0   ; ...and add one: now it is positive
        XOR  T3, A1, T1   ; the same for the second number
        SUB  T3, T3, T1   ; now both are positive
        DIV  RV0, T2, T3  ; divide, with nothing to worry about
        MOD  RV1, T2, T3  ; and the remainder
        XOR  T4, T0, T1   ; FFFF if exactly one of them was negative
        XOR  RV0, RV0, T4 ; if so, make the answer negative
        SUB  RV0, RV0, T4 ; by flipping and adding one again
        XOR  RV1, RV1, T0 ; the remainder takes the first number's sign
        SUB  RV1, RV1, T0 ; in the same way
        BRK               ; stop
```
@after RV0=-3 RV1=-1

−3, remainder −1. And −3 × 2 − 1 is indeed −7.

It looks like a great deal of fuss for one division, and it is. But it never once asks "is this negative?" and goes somewhere else. It does the same fifteen things every time, and arranges for some of them to do nothing.

>* Keep this one. You will want it again in a year, and you will not want to work it out twice.

## arithmetic-exercises | Exercises

1. Turn 13:53:20 back into seconds. Which is the largest time of day that fits in one cell?
2. Write two instructions that tell you whether `T0` is odd, and one instruction that does. All three are different.
3. Multiply `T0` by 10 without MUL or MULI, using two shifts and an addition.
4. Subtract one two-cell number from another. The borrow is the mirror image of the carry: when does it happen?
5. Build a right shift that respects the sign, so that −8 shifted right by one is −4. The mask trick works here too.

# 9 | Decisions and Loops

@epigraph If the machine appears to be thinking, check your branch distances. -- from the fault-finding guide

## flags | No Flags

On most processors of this size, every sum leaves a trail. A little row of flags remembers whether the last result was zero, or negative, or too big, and the next instruction looks at the flags and decides what to do. It works well, until you put one innocent instruction in between and it wipes the flags clean.

The Ripple Machine has no flags. A decision names the two registers it is about. Nothing is remembered between instructions except what you put in a register yourself, and so nothing can be forgotten.

## comparing | Asking a Question

Two instructions ask "is this less than that?" and write the answer into a register, as 1 for yes or 0 for no. They differ only in how they read the numbers:

```asm | Is minus one less than one?
        LI   T0, -1       ; minus one, or 65535
        LI   T1, 1        ; one, beyond dispute
        SLT  T2, T0, T1   ; less than, reading both as signed
        SLTU T3, T0, T1   ; less than, reading both as unsigned
        BRK               ; stop
```
@after T2=1 T3=0

Minus one is less than one. But 65,535 is not. Both answers are right, and using the wrong one is the commonest way to write a loop that never runs, or never stops.

Because the answer is an ordinary number, you can do ordinary things with it. You can add it up to count how often something was true, or use it as a carry, as we did in Chapter 8.

## branches | Taking a Branch

Four instructions compare two registers and, if the condition holds, go somewhere else:

| Instruction | Branches when |
| --- | --- |
| `BEQ a, b, place` | a equals b |
| `BNE a, b, place` | a does not equal b |
| `BLT a, b, place` | a is less than b, signed |
| `BGE a, b, place` | a is greater than or equal to b, signed |

If the condition does not hold, nothing happens, and the next instruction is simply the next one.

Here is a program that finds the larger of two numbers. It guesses the first, and corrects itself if it was wrong:

```asm | The larger of two numbers
        LI   A0, 12       ; the first number
        LI   A1, 30       ; the second number
        MOVE RV0, A0      ; guess that the first is larger
        BGE  A0, A1, done ; if it is, we are finished
        MOVE RV0, A1      ; otherwise the second is the answer
done:   BRK               ; stop
```
@sheet
@after RV0=30

The word `done` is a **label**, a name for an address. Labels exist only on paper. Look at what became of it in the third operand of the BGE: the number `0002`. That is a *distance*. The BGE is at `0203`, `done` is at `0205`, and the difference is 2. To go backwards, the distance is negative.

To fill in a branch by hand: **the address of the place, minus the address of the branch**. Count from the branch itself, not from the instruction after it.

>! A branch with a distance of zero goes to itself, and does so for ever. If the machine has gone quiet and will not come back, press STOP, and this is the first thing to look for.

## missing | The Branches That Are Not There

There is no "branch if greater than". You don't need one. To ask whether a is greater than b, ask whether b is less than a:

| To branch when | Write |
| --- | --- |
| a > b | `BLT b, a, place` |
| a ≤ b | `BGE b, a, place` |
| a is zero | `BEQ a, R0, place` |
| a is negative | `BLT a, R0, place` |
| always | `BEQ R0, R0, place` |
| a < b, unsigned | `SLTU t, a, b` and then `BNE t, R0, place` |
| a ≥ b, unsigned | `SLTU t, a, b` and then `BEQ t, R0, place` |

The last two matter whenever your numbers can pass 32,767. To BLT, 40,000 is a negative number, and therefore less than one.

## loops | Round Again

Branch backwards and you have a loop. This one adds up the numbers from 10 down to 1:

```asm | 10 + 9 + 8 + ... + 1
        LI   T0, 10       ; the number to add next
        LI   T1, 0        ; the total so far
again:  ADD  T1, T1, T0   ; add the number to the total
        DEC  T0           ; the next number is one smaller
        BNE  T0, R0, again ; if it is not zero yet, go round again
        BRK               ; stop
```
@sheet
@after T0=0 T1=55
@trace 3-8 T0 T1 | The first two times round

The BNE is at `0204` and `again` is at `0202`, so the distance is −2, which is `FFFE` on the sheet.

Notice that the loop counts *down*. Counting up to ten would need a register to hold the ten, so as to compare with it. Counting down to zero compares with `R0`, which is always there. When the order doesn't matter, count down.

Counting down and including the zero is just as easy with BGE, since zero is "greater than or equal to" zero. To prove it, here is a countdown you can see. We are borrowing something from Chapter 15: storing a number in data cell `0:0000` prints it as a character on the terminal. The digit 0 is character 48, the digit 1 is 49, and so on up.

```asm | A countdown
        LI   T0, 5        ; start at five
next:   ADDI T1, T0, 48   ; turn the number into a digit character
        STORE T1, R0, R0  ; print it (see Chapter 15)
        DEC  T0           ; count down
        BGE  T0, R0, next ; carry on until we pass zero
        BRK               ; liftoff
```
@output "543210"
@after T0=-1

The loop ends when `T0` becomes −1. That is why BGE has to be signed here. To an unsigned comparison, *every* number is greater than or equal to zero, and the countdown would carry on past zero into 65,535 and never come home.

## euclid | An Old One

This is probably the oldest program in the world. Euclid wrote it down about 2,300 years ago, and it finds the largest number that divides two others exactly. Replace the pair by the second number and the remainder, and repeat until the remainder is zero:

```asm | Euclid's algorithm, for 1071 and 462
        LI   A0, 1071     ; the first number
        LI   A1, 462      ; the second number
loop:   MOD  T0, A0, A1   ; the remainder of the first by the second
        MOVE A0, A1       ; the second becomes the first
        MOVE A1, T0       ; the remainder becomes the second
        BNE  A1, R0, loop ; until there is no remainder
        BRK               ; the answer is in A0
```
@after A0=21
@trace 3-14 A0 A1 | Three times round

Three times round the loop and it has the answer. Euclid did not have a Ripple Machine, and it is hard not to feel that he would have enjoyed one.

## reach | How Far Can a Branch Go?

The distance is a signed cell, so a branch reaches about 32,000 instructions in either direction. You are unlikely to write a loop that long on purpose. But a branch changes only `PC`, never `PCB`, so it can't be used to leave the bank you are in. For that you need a jump, which is the next chapter.

## loops-exercises | Exercises

1. How many instructions does the adding-up program carry out altogether? Work it out from the listing, without running it.
2. Change Euclid's numbers round, so that 462 comes first. What does the extra trip round the loop do?
3. Write a program that counts how many bits of `T0` are 1. One loop, one shift and one ANDI are enough.
4. Print the alphabet. `A` is character 65.
5. What does this do: `BNE T0, T0, 100`? And what could you use `BEQ T0, T0, 1` for?

# 10 | Going Away and Coming Back

@epigraph Before leaving, make a note of where you were. -- sound advice, generally

## jal | Jump and Link

A **subroutine** is a piece of program you can use from many places. Getting there is easy. The interesting problem is getting back, since the subroutine has no idea who called it.

The Ripple Machine's answer is JAL, "jump and link". It does two things at once. It writes down the address of the *next* instruction, and then it jumps. The address goes in the register you name, and the bank goes in `RAB`. The register you name is nearly always `RA`, so there is a shorthand, our fourth: `CALL place` means `JAL RA, bank, place`.

Coming back means jumping to the bank and address you wrote down. That is JALR, "jump and link by register", which takes its destination from two registers instead of two numbers. The fifth and last shorthand is `RET`, which means `JALR R0, RAB, RA`: go to bank `RAB`, address `RA`, and put the link in `R0`, where it disappears.

```asm | A subroutine that doubles
        LI   A0, 21       ; the number to double
        CALL twice        ; go there, and remember to come back
        BRK               ; we come back here
twice:  ADD  RV0, A0, A0  ; the answer is the argument plus itself
        RET               ; go back to whoever called
```
@sheet
@after RV0=42 RA=0x0202
@trace all RA RV0 | There and back

The CALL was at `0201`, so the way back is `0202`, and that is what `RA` holds. Follow the *At* column in the trace: `0200`, `0201`, `0203`, `0204`, `0202`.

Look at the CALL on the coding sheet. Its operands are `0003`, which is register `RA`; `0001`, which is bank 1; and `0203`, which is the address of `twice`. The last two are plain numbers, not registers, and the last one is an address, not a distance. Branches measure how far. Jumps say where.

Now you can see why this program must not end in RET. The monitor called it, and `RA` held the way back to the monitor. Our own CALL wrote over that. So it ends in BRK, like every program here that calls something.

## plainjump | Just Jumping

If you don't want to come back, throw the link away: `JAL R0, 1, place` jumps to a place in bank 1 and remembers nothing. When the link register is `R0`, the machine leaves `RAB` alone as well, so a plain jump inside a subroutine does not spoil the way home.

A plain jump reaches anywhere in the machine. For short distances, `BEQ R0, R0, place` does the same job and doesn't need to know which bank it is in.

## manners | The Manners of Calling

A subroutine and its caller share one workbench. If both reach for `T0`, one of them will be disappointed. So there is an agreement about who may touch what. The processor doesn't enforce it, but everything in this manual follows it:

- Arguments go in `A0` to `A3`, and answers come back in `RV0` and `RV1`.
- A subroutine may scribble on the `A`, `T` and `RV` registers. If the caller cares about what is in them, that is the caller's problem.
- A subroutine must leave `S0` to `S3` as it found them. If you want a value to survive a call, put it there.

Here is a program that relies on all three rules, to print a two-digit number:

```asm | Printing 42
        LI   S0, 42       ; the number, kept where a call will not harm it
        DIVI A0, S0, 10   ; the tens
        CALL digit        ; print them
        MODI A0, S0, 10   ; the units
        CALL digit        ; print them
        BRK               ; stop
digit:  ADDI T0, A0, 48   ; turn the number in A0 into a character
        STORE T0, R0, R0  ; print it
        RET               ; and go back, to a different place each time
```
@output "42"

The same RET went to `0203` the first time and to `0205` the second.

## nested | One Notebook

There is only one `RA`. If a subroutine calls another one, the second CALL writes over the first one's way back. This is what happens to a subroutine that forgets that:

```asm | A subroutine that forgets
        CALL outer        ; the way back is 0201
        BRK               ; we never get here
outer:  CALL inner        ; the way back is now 0203
        RET               ; so this returns... to itself
inner:  RET               ; this one works perfectly
```
@stuck
@trace 1-8 RA | The first eight steps, of infinitely many

`inner` returns correctly to `0203`. The instruction at `0203` is RET, and `RA` still says `0203`. So it returns to `0203`, where it finds a RET. It would do this until the power ran out, or until you press STOP, which is what the button is for. Press it, and the monitor will show you the RET, looking innocent. There isn't even an error, because every single instruction is doing precisely what it should.

A subroutine that calls anything must first save `RA` and `RAB` somewhere safe. The question is where.

## stack | The Stack

You could save them in `S0` and `S1`. But the rules say you must give those back unchanged, so you would have to save *them* first, and now we are going round in circles of a different kind.

The answer is to use memory, in a particular way. Keep a pile. When you need to save something, put it on top of the pile. When you need it back, take it off the top. However many subroutines are in the middle of things, each one finds its own belongings on top when it is time to leave. This is a **stack**.

The machine has no special instructions for it, only a custom. `SB` holds the bank where the pile lives, and `SP` holds the address of the first free place on it. The pile grows upwards. Putting something on takes two instructions, and so does taking it off:

```fragment | Push and pop
        STORE RA, SB, SP  ; push: put RA in the free place...
        INC  SP           ; ...and move up to the next one
        DEC  SP           ; pop: move back down...
        LOAD RA, SB, SP   ; ...and collect what is there
```

Take things off in the opposite order to the one you put them on. And take off exactly as many as you put on, or the next subroutine to leave will collect somebody else's belongings.

## recursion | A Subroutine That Calls Itself

With a stack, a subroutine can call anything. It can even call itself. The factorial of 7 is 7 × 6 × 5 × 4 × 3 × 2 × 1. Another way to say that is "7 times the factorial of 6", and the factorial of 0 is 1. That is already a program:

```asm | Seven factorial, the long way round
        LI   SB, 1        ; keep the stack in bank 1...
        LI   SP, 0        ; ...starting at address 0
        LI   A0, 7        ; seven, please
        CALL fact         ; work it out
        BRK               ; the answer is in RV0
fact:   BNE  A0, R0, more ; is the number zero?
        LI   RV0, 1       ; then the answer is one
        RET               ; and that was easy
more:   STORE RA, SB, SP  ; push the way back
        INC  SP           ; (next free place)
        STORE RAB, SB, SP ; push the bank of the way back
        INC  SP           ; (next free place)
        STORE A0, SB, SP  ; push our own number
        INC  SP           ; (next free place)
        DEC  A0           ; somebody else can do the number below
        CALL fact         ; that somebody is us
        DEC  SP           ; (last used place)
        LOAD A0, SB, SP   ; pop our number
        DEC  SP           ; (last used place)
        LOAD RAB, SB, SP  ; pop the bank of the way back
        DEC  SP           ; (last used place)
        LOAD RA, SB, SP   ; pop the way back
        MUL  RV0, RV0, A0 ; their answer, times our number
        RET               ; done
```
@after RV0=5040 SP=0
@steps

At its deepest, this program is in the middle of `fact` eight times at once. Seven of those are waiting, each with three cells on the pile, so the stack is 21 cells high. Then the pile comes down again, one multiplication at a time, and `SP` ends up back at 0. When a program with a stack goes wrong, look at `SP` first. If it has not come back to where it started, somebody has not tidied up.

A loop would have been shorter and faster. But some problems are naturally made of smaller copies of themselves, and you now have the means to solve them.

>* Save `RAB` even when your whole program fits in one bank. It costs four instructions. One day the program will not fit in one bank, and you will have forgotten this paragraph.

## computed | Jumping to a Number

JALR gets its destination from registers, and a register can hold anything you can calculate. So a program can work out where to go. Here is a menu with three choices:

```asm | Choosing from a menu
        LI   A0, 2        ; the choice: 0, 1 or 2
        MOVE T0, PC       ; we are at 0201
        ADD  T0, T0, A0   ; add the choice
        ADDI T0, T0, 4    ; the menu begins four places further on
        JALR R0, PCB, T0  ; go to that line of the menu, in this bank
        BEQ  R0, R0, tea  ; choice 0
        BEQ  R0, R0, milk ; choice 1
        BEQ  R0, R0, rum  ; choice 2
tea:    LI   RV0, 100     ; a sensible choice
        BRK               ; stop
milk:   LI   RV0, 200     ; also sensible
        BRK               ; stop
rum:    LI   RV0, 300     ; it has been a long chapter
        BRK               ; stop
```
@after RV0=300
@trace all T0 RV0 | Straight to the third line

However long the menu, it takes the same time to choose from it. And look at what this program never mentions: an actual address. It asks `PC` where it is, uses `PCB` for the bank, and gets about by distances. You could move the whole thing somewhere else in memory and it would still work.

>! The machine will jump to whatever number you give it. If the choice is 3, this program ends up in the tea, and if it is 3,000, nobody knows. Check the number first. SLTU does it in one comparison, because a negative choice looks like an enormous one.

## calling-exercises | Exercises

1. Write a subroutine that returns the larger of `A0` and `A1`, and use it twice to find the largest of three numbers. Where do you keep the third number during the first call?
2. Repair the subroutine that forgets, using the stack.
3. The factorial program works for 8 but not for 9. Why? What would you have to change?
4. Turn "Printing 42" into a subroutine that prints any number from 0 to 65,535, without leading zeros. Printing the digits in the right order is the hard part, and a subroutine that calls itself makes it easy.
5. Why does the machine put the old `PCB` in `RAB` even when you are calling a subroutine in the same bank?

# Part III | Memory

The workbench has thirty-two places on it. The warehouse has rather more. These three chapters are about the warehouse: how it is divided up, how to find things in it, and why there are really two of them, side by side, which look identical and have nothing to do with each other.

The last chapter is about a program that reaches into the second warehouse and rearranges itself. We recommend reading the other two first.

# 11 | Banks

@epigraph Every cell has an address. Some of them have neighbours you would not expect. -- from the installation guide

## addresses | Two Numbers Make an Address

A register can hold 65,536 different numbers, so it can name 65,536 different cells. That is not enough memory for a machine with ambitions, and so the Ripple Machine names a cell with two numbers instead of one.

Data memory is divided into **banks** of {{bank}} cells each. The first number says which bank. The second, called the **offset**, says how far into it. We write them with a colon in between, the bank first, and always in hex: `1:0040` is the cell at offset 40 (that is 64 in decimal) in bank 1.

Your machine has four banks of data memory, counted from zero, and the last offset in each one is `{{lasthex}}`.

At the monitor, `D 1:0040` shows you that cell, and `W` writes to it.

## loadstore | Fetching and Carrying

Only two instructions touch data memory. STORE carries a cell from a register to memory, and LOAD carries one back. Each of them needs to know which bank and which offset, and gets both from registers:

```asm | There and back again
        LI    T0, 1       ; the bank
        LI    T1, 0x0040  ; the offset
        LI    T2, 1234    ; something to remember
        STORE T2, T0, T1  ; put it in cell 1:0040
        LOAD  T3, T0, T1  ; fetch it again, into a different register
        BRK               ; stop
```
@after T3=1234
@memory 1:0040=1234

Loading a cell does not empty it. The number stays in memory until something else is stored on top of it, and you can fetch it as often as you like.

Those are the only two. You can't add a number to a cell in memory, or compare two cells, or copy one to another, without bringing them to the workbench first. If that sounds like a lot of walking, it is. Good programs fetch a thing once, do everything they need to it, and put it back once.

## trap | The Trap

Now for the mistake that everybody makes. It is very tempting to write the bank and the offset straight into the instruction. Here is somebody who wants to put 99 in cell `2:0005`:

```asm | Where did it go?
        LI    T0, 99      ; the number to store
        LI    RV0, 7      ; something unrelated
        STORE T0, 2, 5    ; store it at bank 2, offset 5. Surely?
        BRK               ; stop
```
@sheet
@memory 2:0005=0 1:0007=99

Cell `2:0005` is untouched. The 99 went to `1:0007`, where nobody is ever going to look for it. Don't take our word for it. Look at both, with `D 2:5` and `D 1:7`.

The operands of LOAD and STORE are **always** register numbers. The machine read `0002` and `0005` on the coding sheet and did as it was told. Register 2 is `PCB`, which held 1, because the program is in code bank 1. Register 5 is `RV0`, which held 7. So the bank was 1 and the offset was 7. It is perfectly logical, and it can ruin an entire evening.

The cure is to use register names and nothing else. `STORE T0, T1, T2` can only mean one thing. If you find yourself writing a digit in the second or third place of a LOAD or a STORE, put the pencil down.

>* There is one honest exception. When the bank or the offset really is zero, write `R0`. It is a register, and it holds zero.

## places | A Place for Everything

Bank 0 is not like the others. Its first cells aren't memory at all. They are wired to the outside world: the terminal, the screen, the disk. Storing a number there can print a letter or start a drawing, which is wonderful when you mean it. Part IV is about those cells. Further along in the same bank, the monitor keeps its own things. Until Part IV, stay out of bank 0.

The monitor also uses the beginning of bank 3. Among other things, that is where it keeps your registers while your program is stopped. Banks 1 and 2 are entirely yours.

For the rest, there is a custom, and registers to go with it. `GP` holds the number of the bank where a program keeps its data, usually 1. `SB` holds the number of the bank where it keeps its stack, usually 2. The factorial program in Chapter 10 had no data, so its stack moved into bank 1, but normally each of them gets a bank to itself. A stack grows upwards, and it does not look where it is going.

## tables | Tables

Since the offset is just a number in a register, you can calculate it. That one fact gives you lists, tables, text, queues, and most of what people mean by "data". Put the things side by side in memory, remember where the first one is, and add.

This program builds a table of square numbers at `1:0100`, and then uses it to look up the square of 7:

```asm | A table of squares
        LI   GP, 1        ; our data lives in bank 1
        LI   T0, 0        ; the number to square
        LI   T3, 10       ; stop before this one
fill:   MUL  T1, T0, T0   ; its square
        ADDI T2, T0, 0x0100 ; its place: the start of the table, plus the number
        STORE T1, GP, T2  ; write it there
        INC  T0           ; the next number
        BNE  T0, T3, fill ; until the table is full
        LI   T0, 7        ; now, what is seven squared?
        ADDI T2, T0, 0x0100 ; find its place in the same way
        LOAD RV0, GP, T2  ; and simply read the answer
        BRK               ; stop
```
@after RV0=49
@memory 1:0100-0109=0,1,4,9,16,25,36,49,64,81 | The table

The machine could have multiplied 7 by 7 in one instruction, so this table is not much of a bargain. But the method doesn't care what is in the table. It could be the cosines of ninety angles, or the number of days in each month.

Notice the first item is at `1:0100` exactly, with nothing added. That is why programmers count from zero. The number of an item is not its position in the queue. It is how far it is from the front.

When each item takes up more than one cell, multiply before you add. If a customer is four cells, then customer 5 begins 20 cells from the front, and the third cell of that customer is two further on. Nobody will stop you from miscounting, so draw a picture.

## text | Text

A piece of text is a table of letters, one to a cell. The only question is how to know where it ends. The usual answer is to put a zero after the last letter, since no letter has the number zero:

```asm | Saying something
        LI   GP, 1        ; our data lives in bank 1
        LI   T1, 0x0200   ; the text will start at 1:0200
        LI   T0, 72       ; H
        STORE T0, GP, T1  ; store it
        INC  T1           ; next place
        LI   T0, 73       ; I
        STORE T0, GP, T1  ; store it
        INC  T1           ; next place
        STORE R0, GP, T1  ; a zero, to mark the end
        LI   A0, 0x0200   ; where the text starts
        CALL say          ; print it
        BRK               ; stop
say:    LOAD T0, GP, A0   ; fetch the next letter
        BEQ  T0, R0, over ; a zero means there are no more
        STORE T0, R0, R0  ; print it (see Chapter 15)
        INC  A0           ; move along
        BEQ  R0, R0, say  ; and go round again
over:   RET               ; that was all of it
```
@output "HI"
@memory 1:0200-0202=72,73,0 | The text in memory

The first half of that program is dull, because putting things in memory by hand is dull. The second half, `say`, is worth keeping. It prints any text of any length, and it is six instructions long.

>! Forget the zero and `say` will print your text, and then whatever is in memory after your text, and then whatever is after that. It stops when it happens to meet a zero. This is an excellent way to see what your memory looks like, but a poor way to say HI.

## edge | The Edge of a Bank

The last cell of bank 1 is `1:{{lasthex}}`. But a register can hold numbers larger than that. What is at `1:{{bankhex}}`?

```asm | One step too far
        LI   T0, 1        ; bank 1...
        LI   T1, 0x{{bankhex}}  ; ...at one past the last offset
        LI   T2, 77       ; a number to recognise
        STORE T2, T0, T1  ; store it there, wherever that is
        LI   T0, 2        ; now look in bank 2...
        LOAD T3, T0, R0   ; ...in its very first cell
        BRK               ; stop
```
@after T3=77

It is the first cell of bank 2. To find a cell, the machine multiplies the bank number by {{bank}} and adds the offset, without checking whether the offset was sensible. Banks are laid end to end, so a slightly large offset lands slightly inside the next bank.

Don't make a habit of it. The trick runs out at offset `FFFF`, after which the next offset is `0000`, and you are suddenly back at the start of the bank you came from. And if there is no next bank, because you were in the last one, the machine stops dead and needs a RESET.

To walk safely through something larger than a bank, take one careful step at a time:

```asm | Walking from one bank into the next
        LI   A0, 1        ; begin in bank 1...
        LI   A1, 0x{{nearhex}}  ; ...two cells from the end
        LI   S0, 1        ; the first number to write
        LI   S1, 5        ; stop before this one
more:   STORE S0, A0, A1  ; write the number
        CALL next         ; step to the next cell
        INC  S0           ; the next number
        BNE  S0, S1, more ; until four are written
        BRK               ; stop
next:   INC  A1           ; one cell along
        LI   T0, 0x{{bankhex}}  ; the size of a bank
        BNE  A1, T0, same ; not at the end yet? nothing more to do
        LI   A1, 0        ; otherwise start again at offset zero...
        INC  A0           ; ...of the next bank
same:   RET               ; the new address is in A0 and A1
```
@memory 1:{{nearhex}}-{{lasthex}}=1,2 2:0000-0001=3,4 | Two cells on each side of the edge

`next` hands its answer back in `A0` and `A1` instead of `RV0` and `RV1`. That is a small liberty with the manners of Chapter 10, and the comment owns up to it.

Most programs never need this. If everything you have fits in one bank, keep the bank number in `GP`, do sums on the offset, and forget there is an edge at all.

## banks-exercises | Exercises

1. Write a program that fills `1:0000` to `1:000F` with the number 7.
2. Add up the table of squares. Then find the largest number in it, without using the fact that it is the last one.
3. Write a subroutine that measures a piece of text: given its offset in `A0`, return the number of letters in `RV0`, not counting the zero.
4. Write a subroutine that copies `A2` cells from offset `A0` to offset `A1`, both in the bank in `GP`. Then use it to move ten cells one place to the right. What goes wrong, and in which direction should you have copied?
5. In "Where did it go?", what would `STORE T0, 1, 5` have done instead? Work out which bank it would ask for, and you will see why we suggest doing this one on paper.

# 12 | Two Memories

@epigraph Not to be confused with the other one. -- label on the other one

## apart | Side by Side

When Chapter 7 said that programs live in their own memory, separate from data, it meant it. The Ripple Machine has two memories. One holds cells, and is the subject of Chapter 11. The other holds instructions, and the processor fetches its work from there. Both have banks and offsets, and both start at `0:0000`. They are not the same place. At the monitor, you choose between them with the letter in front: `I` for instructions, `D` for data.

So an address on its own is only half an answer. There is a *data* cell `D 1:0300` and a *code* address `I 1:0300`, and they can be used at the same time without ever meeting:

```asm | The same address, twice
        LI   T0, 1        ; bank 1
        LI   T1, 0x0300   ; offset 0300
        LI   T2, 999      ; a number
        STORE T2, T0, T1  ; store it in data memory at 1:0300
        CALL there        ; call the subroutine in code memory at 1:0300
        BRK               ; stop
AT 1:0300                 ; what follows goes further along in code memory
there:  LI   RV0, 5       ; a subroutine that answers five
        RET               ; go back
```
@sheet
@after RV0=5
@memory 1:0300=999
@code 1:0300-0301

The line `AT 1:0300` is not an instruction. It is a note to whoever is filling in the coding sheet, saying that what follows goes at that address.

LOAD and STORE only ever see data memory. The processor only ever fetches instructions from code memory. This is called a **Harvard** machine, after an early computer at Harvard that kept its program on paper tape and its numbers somewhere else entirely. Chapter 1 tells how the Ripple Machine came by the same idea.

## safety | What You Gain

On a machine with a single memory, a program that stores something in the wrong place may store it on top of itself. A little later, the processor arrives there and finds a customer's telephone number, and does its best to carry it out. Some of the most memorable moments in computing have begun this way.

It can't happen here. A STORE that goes astray can spoil your data, but it can't reach your program. The other half of the accident is impossible too, since the processor cannot wander into your data and start obeying it.

The price is that a program can't keep its tables alongside its instructions, and LOAD can't read them if it did. If your program needs the days of the month, it has to put them in data memory itself, one LI and one STORE at a time. You may have noticed this in "Saying something".

## codebanks | Banks of Code

A bank of code memory has room for {{bank}} instructions, and each address holds a complete one, all four cells of it. `PC` is the offset and `PCB` is the bank.

Your machine has two. Bank 0 belongs to the monitor, and bank 1 is yours. But the monitor needs only a little of bank 0, and its owners have kindly promised you the last two places in it, `0:{{nearhex}}` and `0:{{lasthex}}`. That is just enough to find out what happens at the edge.

When the processor reaches the end of a bank, it steps into the next one by itself:

```asm | Over the edge
AT 0:{{nearhex}}                 ; begin two instructions before the end of bank 0
        LI   T0, 1        ; one
        INC  T0           ; two: this is the last instruction in bank 0
        INC  T0           ; three: and this is the first in bank 1
        BRK               ; stop
```
@after T0=3
@trace all PCB T0 | Walking into bank 1

Start this one with `G 0:{{nearhex}}`. Its last two instructions are at the very beginning of bank 1, well below the place where your programs usually go.

The trace shows `PCB` as it was left *after* each step, so it changes on the instruction before the edge.

Walking forward is easy, then. Jumping is where you have to think. A branch holds a distance, and changes only `PC`. It can't go to another bank. JAL and CALL hold a bank and an offset, and can go anywhere. JALR takes both from registers, and can also go anywhere.

If you need to *branch* to another bank, do it in two steps. Turn the question round, and use a branch to hop over a jump:

```fragment | If T0 is zero, go a long way
        BNE  T0, R0, stay ; not zero? hop over the next instruction
        JAL  R0, 1, far   ; zero: jump to bank 1 and do not look back
stay:   NOP               ; the program continues here
```

## wayback | Why There Is a RAB

Two places at the end of bank 0 are also enough for the shortest possible program that calls something in another bank:

```asm | A call from next door
AT 0:{{nearhex}}                 ; the last two places in bank 0
        CALL there        ; call a subroutine in the other bank
        BRK               ; and back again
AT 1:0300                 ; somewhere in bank 1
there:  LI   RV0, 5       ; a subroutine that answers five
        RET               ; go back, to the right bank
```
@after RV0=5 RA=0x{{lasthex}} RAB=0
@trace all PCB RA RAB | Out of one bank and home again

`RA` held the offset to return to, but the offset alone would have meant `1:{{lasthex}}`, at the far end of the wrong bank. `RAB` held the other half.

That is why CALL always writes down both, and RET always uses both. It is also why the stack in Chapter 10 saved both, even though everything in that program was in one bank and the second number never changed. We said that one day your program would not fit in one bank. This is the day.

## lastplace | The Worst Place for a CALL

There is one address where a CALL misbehaves, and in years of use you may never meet it. If you do, you will be very glad to have read this page.

It is the last address in a bank:

```asm | A CALL in the last place
AT 0:{{nearhex}}                 ; two instructions before the end of bank 0
        LI   T0, 0        ; nothing counted yet
        CALL idle         ; the very last place: call a subroutine that does nothing
        INC  T0           ; count to one: this is at 1:0000
        BRK               ; stop
idle:   RET               ; come straight back
```
@after T0=2
@trace all RA RAB T0 | One instruction, carried out twice

The program counts to one, and gets two.

The trace tells the story. CALL writes down the next offset, which is `{{bankhex}}`, and the bank, which is 0. There is no offset `{{bankhex}}` in bank 0. As we saw in Chapter 11, it lands on the first place in bank 1, so the RET does arrive at the right instruction, and the INC is carried out. But `PC` says `{{bankhex}}`, and when the processor comes to move on, it notices that it is past the end of the bank. So it does what it always does at the end of a bank. It goes to the start of the next one, and the INC is carried out again.

The cure is to put a NOP in the last place, and the CALL after it.

## memories-exercises | Exercises

1. A program is 1,000 instructions long. How many cells of data memory does it take up?
2. A full bank of code memory holds {{bank}} instructions. How many cells is that altogether?
3. Rewrite `BLT A0, A1, place` for the case where `place` is in bank 0.
4. Can a program find out which code bank it is running in? Can it find out how long it is?
5. Would "A CALL in the last place" have gone wrong if the instruction at `1:0000` had been `LI T0, 1`? What does that tell you about finding this kind of mistake?

# 13 | Programs That Write Programs

@epigraph Then who wrote this one? -- the Chairman, at an emergency meeting

## door | The Door in the Wall

Chapter 12 built a wall between code and data, and explained how much safer everyone is for having it. There is a door in it.

It has to be there. Programs don't grow in code memory. Something must put them in, and that something is a program too. So the machine has two more instructions for moving things about, and these two work on code memory:

| Instruction | What it does |
| --- | --- |
| `LOADC R0, bank, offset` | Copy one instruction from code memory into `X0` to `X3` |
| `STORC R0, bank, offset` | Copy `X0` to `X3` into code memory as one instruction |

As with LOAD and STORE, the bank and the offset come from registers. The first operand is not used. Write `R0` there.

An instruction is four cells, so it takes four registers to hold one, and they are always the same four: the opcode in `X0` and the operands in `X1`, `X2` and `X3`. This is the job those registers were made for. Here is a program reading one of its own instructions:

```asm | Reading an instruction
        LI   T0, target   ; the offset of the instruction to read
        LOADC R0, PCB, T0 ; read it, from the bank we are in
target: LI   T1, 1234     ; this one
        BRK               ; stop
```
@after X0=14 X1=16 X2=1234 X3=0

Opcode `0E` is LI, register 16 is `T1`, and the number is 1,234. It is a line from a coding sheet. Notice that LOADC only *looked* at the instruction. A moment later the processor arrived there in the ordinary way, and carried it out.

When a label appears in an LI, as `target` does here, it stands for the offset of that line. You fill it in by hand like any other.

## patch | Changing Your Mind

Once an instruction is in registers it is only four numbers, and you can do sums on numbers:

```asm | A program that changes its mind
        LI   T0, target   ; the offset of the instruction to change
        LOADC R0, PCB, T0 ; fetch it
        INC  X2           ; add one to its second operand
        STORC R0, PCB, T0 ; put it back
target: LI   T1, 41       ; at least, that is what it said this morning
        BRK               ; stop
```
@after T1=42
@trace 3-5 X0 X1 X2 X3 T1 | The instruction changes just before it is used
@code 1:0204

The listing says 41, and the register says 42. The listing is out of date. It was true when the program started.

The change took effect at once. The STORC wrote to the very next instruction, and the processor fetched the new version. It does not read ahead, and it keeps no private copy of what used to be there. If you have worked on machines that do, you may stop holding your breath.

>! From now on, "what does this program do?" has a second half: "and when did you last look?" A listing on paper describes a program that writes to itself only until it does. If you use this, say so in the comments, in capital letters.

## build | Starting from Nothing

You needn't start from an instruction that already exists. Any four numbers will do, and Chapter 7 told you which ones. This program writes the doubling subroutine from Chapter 10 into an empty part of code memory, two instructions from scratch, and then calls it:

```asm | Writing a subroutine, then calling it
        LI   T0, 0x1000   ; we will write at 1:1000
        LI   X0, 0x01     ; opcode ADD
        LI   X1, 5        ; the result goes in RV0
        LI   X2, 7        ; A0...
        LI   X3, 7        ; ...plus A0
        STORC R0, PCB, T0 ; write that, in the bank we are in
        LI   X0, 0x14     ; opcode JALR
        LI   X1, 0        ; keep no link
        LI   X2, 4        ; the bank is in RAB
        LI   X3, 3        ; the offset is in RA: this is a RET
        INC  T0           ; the next place
        STORC R0, PCB, T0 ; write that
        LI   A0, 21       ; the number to double
        JAL  RA, 1, 0x1000 ; call the subroutine that did not exist a moment ago
        BRK               ; stop
```
@after RV0=42
@trace 14-17 RA RAB RV0 | Calling it
@code 1:1000-1002

The numbers on the right of each LI are straight off a coding sheet. You are watching a program do hand assembly, and it did not even need a pencil.

Have a look at the third line of code memory. We wrote two instructions, and `1:1002` holds a NOP. So does every other place in your code bank that nobody has written to. It's a considerate choice. A processor that strays into them will walk quietly to the far end without breaking anything.

>* Only the lower half of `X0` is kept when you write an instruction, because an opcode never needs more. The operands keep all sixteen bits.

## moving | A Program That Moves House

Now we can do something properly unsettling. This program copies itself to `1:1000`, every instruction, and then jumps across into the copy:

```asm | Moving house
start:  LI   T0, start    ; the old address: begin with this very instruction
        LI   T1, 0x1000   ; the new address
        LI   T2, end      ; stop when we get here
copy:   LOADC R0, PCB, T0 ; pick up an instruction
        STORC R0, PCB, T1 ; put it down at the new address
        INC  T0           ; the next one
        INC  T1           ; and the next place
        BNE  T0, T2, copy ; until we have them all
        SUB  T4, T1, T0   ; how far have we moved?
        LI   T3, landed   ; the place to arrive at...
        ADD  T3, T3, T4   ; ...in the new house
        JALR R0, PCB, T3  ; jump there
landed: MOVE RV0, PC      ; where are we?
        BRK               ; stop
end:                      ; one past the last instruction
```
@after RV0=0x100C
@trace 76-79 RV0 | The last four steps
@code 1:020C 1:100C | The same instruction at the old address and the new

`RV0` says `100C`. The last two instructions were carried out by the copy. The original is still sitting at `1:020C`, two instructions from the end, and it will never get there.

When the program stops, the monitor's prompt says `I 1:100D`, although you started it at `1:0200`. That is the new house.

The copy works because nothing it does after landing depends on where it is. The branch helps, too: it holds a distance, and the distance from the BNE to `copy` is the same everywhere. If the loop had ended with a JAL to `1:0203`, the copy would have contained a jump to `1:0203` as well, straight back into the original.

A program that can run anywhere is called **position-independent**. You met one already, at the end of Chapter 10. The recipe is short: branch by distance, use `PCB` when you need the bank, and never write down where you are.

## should | Should You?

There are good reasons to write to code memory. Loading a program from a disk is one, and every machine does it every day. Making a special-purpose subroutine on the spot, with the numbers already built in, is another. And now and then it is simply the most enjoyable way to do something.

There are bad reasons, too. If you are patching a number into an instruction because you didn't want to use up a register, use the register. There are thirty-two of them. If you are patching a branch to remember a decision, remember the decision.

A program running in user mode can't use STORC at all. Chapter 24 explains how that door is locked, and who keeps the key.

## writing-exercises | Exercises

1. What four numbers would you put in `X0` to `X3` to write a HALT? And a NOP?
2. Change "A program that changes its mind" so that it alters the opcode, and turns an ADD into a SUB.
3. Write a program that puts five `INC T0` instructions into bank 1, followed by a RET, and calls them. Then make the number five come from a register.
4. Make "Moving house" move twice, to `1:1000` and then on to `1:2000`. Change as little as possible.
5. Write a program that counts how many NOPs it contains.

# Part IV | The Outside World

Until now the Ripple Machine has been talking to itself. It has added, sorted, copied and occasionally rewritten itself, and apart from a few borrowed characters on the terminal, nobody outside would have known.

This part is about everything on the other end of a wire: the terminal, the screen, the disk, the keyboard and the clock. There are no special instructions for any of them. You have already met the only two you need.

# 14 | Thirty-Two Magic Cells

@epigraph Please do not store anything in the doorbell. -- from the installation guide

## magic | Cells That Do Things

In Chapter 11 we asked you to stay out of data bank 0. Here is why. The first thirty-two cells of data memory are not memory. Each is connected to a piece of equipment, and when you LOAD or STORE there, you are talking to the equipment:

```asm | A cell that does not remember
        LI   T0, 65       ; the letter A
        STORE T0, R0, R0  ; store it in cell 0:0000
        LOAD T1, R0, R0   ; now load it back
        BRK               ; stop
```
@output "A"
@after T0=65 T1=0

We stored 65 and got back 0. An ordinary cell would be embarrassed. But this one is the terminal, and the 65 is not *in* it. It went down the wire and came out as a letter. There is nothing there to load.

This arrangement is called **memory-mapped input and output**. It means the processor needs no special instructions for printing or drawing, and everything you know about LOAD and STORE still applies. It also means that a LOAD can have consequences, which takes some getting used to.

## table | The Whole Front Desk

| Cell | Hex | What it is | Store | Load | Chapter |
| --- | --- | --- | --- | --- | --- |
| 0 | `0000` | Terminal output | prints a character | always 0 | 15 |
| 1 | `0001` | Terminal ready | ignored | 1 when it can print | 15 |
| 2 | `0002` | Terminal input | ignored | takes the next character | 15 |
| 3 | `0003` | Terminal waiting | ignored | 1 if a character is waiting | 15 |
| 4 | `0004` | Random number | ignored | a new number every time | 16 |
| 5 | `0005` | Random seed | sets the seed | half of where it has got to | 16 |
| 6 | `0006` | Screen mode | chooses the mode | the mode | 17, 18 |
| 7 | `0007` | Screen status | ignored | 1 for ready, plus 2 for shown | 17 |
| 8 | `0008` | Screen control | 1 turns on, 2 clears the text | 1 if it is on | 17 |
| 9 | `0009` | Show the screen | anything but 0 shows it | always 0 | 17, 18 |
| 10 | `000A` | Arithmetic unit | see the supplement | 1 | |
| 11 | `000B` | Front panel | for the monitor only | 0 while your program runs | |
| 12 to 15 | `000C` to `000F` | Not connected | ignored | always 0 | |
| 16 | `0010` | Picture size | sets the size | the size | 18 |
| 17 | `0011` | Disk block | chooses a block | always 0 | 19 |
| 18 | `0012` | Disk position | chooses a position | always 0 | 19 |
| 19 | `0013` | Disk data | writes a cell | reads a cell | 19 |
| 20 | `0014` | Disk control | commits | the state of things | 19 |
| 21 to 26 | `0015` to `001A` | Interrupts | | | 22 |
| 27 to 31 | `001B` to `001F` | The mailbox | | | 20 |

Straight after them, from cell 32 to cell 1031, come the thousand cells of the text screen. Those *are* memory. They remember what you put there, and Chapter 17 turns them into a picture. After that, from cell 1032, come the monitor's own belongings. Leave those alone.

You don't need to learn this table. You need to know where it is. It is printed again at the back.

## habits | Three Habits

**Use `R0` for the bank.** All of these cells are in bank 0, so the second operand is always `R0`, and only the offset needs a register. If you see `R0` in the middle of a LOAD or a STORE, the program is dealing with the outside world.

**Give the offset a name in the comment.** `LI T1, 9` could be anything. `LI T1, 9 ; the "show" cell` could not.

**Load once.** If you need a value from a device twice, load it into a register and use the register. The second LOAD might not give you the same thing. Reading the terminal takes a character *away*, and reading the random number cell gives you a new one:

```asm | Asking the same question twice
        LI   T0, 4        ; the random number cell
        LOAD T1, R0, T0   ; ask for a number
        LOAD T2, R0, T0   ; ask again, in exactly the same way
        BRK               ; stop
```
@after T1 T2

## magic-exercises | Exercises

1. What happens if you store 65 in cell 3?
2. Look at cell `D 0:0004` from the monitor, several times. Then look at `D 0:0000`. What do you expect to see, and why?
3. `STORE T0, R0, R0` prints a character. In Chapter 11, the routine `say` would print whatever it found in memory, until a zero. What would it do if you gave it offset 0 in bank 0? Think about what each LOAD would return.

# 15 | The Terminal

@epigraph It said hello. I said hello back. -- Billy Beginner, very quietly

## printing | Printing

Storing a number in cell 0 prints one character. Only the lower half of the cell is used, and the upper half is ignored. The numbers are the ones everybody uses: 65 to 90 are the capital letters, 97 to 122 the small ones, 48 to 57 the digits, and 32 is a space. Number 10 starts a new line. The whole list is at the back.

Printing more than one character means going through a piece of text, as `say` did in Chapter 11. The dull part was getting the text into memory. From here on, when a program needs something in data memory before it begins, we will write a DATA line:

```asm | Introducing itself
DATA 1:0200 "Hello. I am a Ripple Machine.", 10, 0 ; the text, a new line, and a zero to end it
        LI   GP, 1        ; our data lives in bank 1
        LI   A0, 0x0200   ; where the text starts
        CALL say          ; print it
        BRK               ; stop
say:    LOAD T0, GP, A0   ; fetch the next letter
        BEQ  T0, R0, over ; a zero means there are no more
        STORE T0, R0, R0  ; print it
        INC  A0           ; move along
        BEQ  R0, R0, say  ; and go round again
over:   RET               ; that was all of it
```
@output "Hello. I am a Ripple Machine.\n"
@memory 1:0200-020F | The first sixteen cells of the text

Like AT, DATA is not an instruction. It is a note saying what must already be in data memory when the program starts, one cell after another from the address given. A word in quotation marks stands for the numbers of its letters. The coding sheet shows all of them. To type them in, select `D 1:0200` at the monitor and give each cell a `W` of its own. Then select `I 1:0200` for the program. The two addresses look alike, but as Chapter 12 explained, they are in different memories.

>* A careful program looks at cell 1 before each character and waits until it says 1, in case the terminal is still busy with the last one. The terminal supplied with your machine is always ready, and the programs in this manual take advantage of that.

## numbers | Printing Numbers

Here is something that surprises people. The machine knows that 48,879 is 48,879, but it has no idea how to write it down. Storing it in cell 0 prints one peculiar character. To see `48879` you must work out the five digits and print them one at a time.

Dividing by 10 gives the last digit as the remainder. Unfortunately, the last digit is the first one you find, and you need to print it last. You could save the digits up in a table and print it backwards. Or you could notice that "print 48879" means "print 4887, and then a 9", and let a subroutine call itself:

```asm | Any number, in decimal
        LI   SB, 1        ; a place for the stack
        LI   SP, 0        ; it starts empty
        LI   A0, 48879    ; the number
        CALL number       ; print it
        BRK               ; stop
number: STORE RA, SB, SP  ; push the way back
        INC  SP           ; (next free place)
        STORE RAB, SB, SP ; push its bank
        INC  SP           ; (next free place)
        STORE A0, SB, SP  ; push the number
        INC  SP           ; (next free place)
        DIVI A0, A0, 10   ; everything except the last digit
        BEQ  A0, R0, last ; if that is nothing, there is nothing to print first
        CALL number       ; otherwise print that first
last:   DEC  SP           ; (last used place)
        LOAD A0, SB, SP   ; pop the number
        DEC  SP           ; (last used place)
        LOAD RAB, SB, SP  ; pop the bank of the way back
        DEC  SP           ; (last used place)
        LOAD RA, SB, SP   ; pop the way back
        MODI A0, A0, 10   ; the last digit
        ADDI A0, A0, 48   ; as a character
        STORE A0, R0, R0  ; print it
        RET               ; done
```
@output "48879"
@after SP=0

This was one of the exercises in Chapter 10, so if you did it, compare notes. There is no special case for zero, and no code to suppress leading zeros. Both come out right by themselves, which is the sort of thing that makes people fond of recursion.

Hexadecimal is easier, because each digit is exactly four bits. Shift the digit you want to the bottom, cut off the rest, and look up its character in a table:

```asm | The same number, in hex
DATA 1:0300 "0123456789ABCDEF"    ; the sixteen digits, in order
        LI   GP, 1        ; our data lives in bank 1
        LI   A0, 48879    ; the number
        LI   T1, 12       ; shift by 12 to get the first digit
digit:  SRL  T0, A0, T1   ; slide the digit to the bottom
        ANDI T0, T0, 15   ; cut off everything above it
        ADDI T0, T0, 0x0300 ; its place in the table
        LOAD T0, GP, T0   ; the character to print
        STORE T0, R0, R0  ; print it
        ADDI T1, T1, -4   ; the next digit is four bits further down
        BGE  T1, R0, digit ; until all four are done
        BRK               ; stop
```
@output "BEEF"

## listening | Listening

Cell 3 tells you whether anybody has typed anything. If it says 1, loading cell 2 gives you the next character and takes it away. If nothing is waiting, cell 2 gives 0.

So to wait for a key, go round and round looking at cell 3. This is called **polling**, and it is exactly as glamorous as it sounds. Here is a program that listens, and repeats everything back rather too loudly:

```asm | The shouting machine
        LI   S0, 3        ; the "waiting" cell
        LI   S1, 2        ; the "input" cell
        LI   S2, 10       ; the number of the Return key
wait:   LOAD T0, R0, S0   ; is anything waiting?
        BEQ  T0, R0, wait ; no: ask again
        LOAD T0, R0, S1   ; yes: take it
        BEQ  T0, S2, done ; Return means we are finished
        ADDI T1, T0, -97  ; how far past the letter a is it?
        LI   T2, 26       ; there are 26 letters
        SLTU T1, T1, T2   ; 1 if it is one of them
        SLLI T1, T1, 5    ; 32 if it is, 0 if it is not
        SUB  T0, T0, T1   ; capitals are 32 below the small letters
        STORE T0, R0, R0  ; say it back
        BEQ  R0, R0, wait ; and listen for the next one
done:   BRK               ; stop
```
@input "is anybody there?\n"
@output "IS ANYBODY THERE?"

Three lines in the middle deserve a second look. To ask whether a character is between `a` and `z`, you would expect to need two comparisons. Subtract the number of `a` first, and one is enough. Anything below `a` goes below zero and wraps round to an enormous number, so a single unsigned "is it less than 26?" catches both ends.

The monitor listens to the same keyboard, but only when it has the machine. While your program is running, the keys are yours.

The terminal does not print what you type. That is up to your program. If you want to see your typing, store each character back in cell 0 as it arrives. It means a program can ask for a password without showing it, and it also means a program can forget.

Most keys send one character. Return sends 10, Backspace sends 8 and Escape sends 27. The arrow keys send three characters in a row, starting with 27, which is a tradition older than this machine and no easier to explain. If you want to know about keys and not characters, such as whether one is being held down, see Chapter 21.

## calculator | A Pocket Calculator, More or Less

Reading a number is printing one in reverse. Start with nothing. For every digit that arrives, multiply what you have by ten and add the digit. With that, and the `number` routine from a few pages ago, the machine can finally do something that people will pay for:

```asm | An adding machine
        LI   SB, 1        ; a place for the stack
        LI   SP, 0        ; it starts empty
        CALL read         ; read the first number
        MOVE S0, RV0      ; keep it where a call will not harm it
        CALL read         ; read the second number
        ADD  A0, S0, RV0  ; add them up
        CALL number       ; print the answer
        BRK               ; stop
read:   LI   RV0, 0       ; nothing yet
        LI   T1, 3        ; the "waiting" cell
        LI   T2, 2        ; the "input" cell
        LI   T3, 10       ; Return, and also the number ten
wait:   LOAD T0, R0, T1   ; is anything waiting?
        BEQ  T0, R0, wait ; not yet
        LOAD T0, R0, T2   ; take it
        BEQ  T0, T3, home ; Return: the number is complete
        MUL  RV0, RV0, T3 ; move what we have one place to the left
        ADDI T0, T0, -48  ; turn the character into a digit
        ADD  RV0, RV0, T0 ; and put it on the end
        BEQ  R0, R0, wait ; next
home:   RET               ; the number is in RV0
number: STORE RA, SB, SP  ; push the way back
        INC  SP           ; (next free place)
        STORE RAB, SB, SP ; push its bank
        INC  SP           ; (next free place)
        STORE A0, SB, SP  ; push the number
        INC  SP           ; (next free place)
        DIVI A0, A0, 10   ; everything except the last digit
        BEQ  A0, R0, last ; nothing? then there is nothing to print first
        CALL number       ; otherwise print that first
last:   DEC  SP           ; (last used place)
        LOAD A0, SB, SP   ; pop the number
        DEC  SP           ; (last used place)
        LOAD RAB, SB, SP  ; pop the bank of the way back
        DEC  SP           ; (last used place)
        LOAD RA, SB, SP   ; pop the way back
        MODI A0, A0, 10   ; the last digit
        ADDI A0, A0, 48   ; as a character
        STORE A0, R0, R0  ; print it
        RET               ; done
```
@input "21\n21\n"
@output "42"
@steps

It is not a very good calculator. It believes everything it is told: type a letter and it will do arithmetic on that too. But everything in it is a piece you already knew, and it talks, listens and gets the right answer.

## terminal-exercises | Exercises

1. Make the shouting machine whisper instead, turning capitals into small letters.
2. Make the adding machine show what you type as you type it.
3. Make it ignore any character that is not a digit. The "between" trick helps.
4. Write a program that reads a line of text and prints it backwards. Where will you keep it?
5. Print a negative number with a minus sign. How will your subroutine know the number is meant to be negative?

# 16 | Chance

@epigraph The numbers are guaranteed to be unpredictable to anybody who has not read this chapter. -- from the warranty card

## random | A Cell Full of Surprises

Every time you load cell 4, you get a different number between 0 and 65,535. To bring it down to a useful size, divide and keep the remainder. MODI by 6 gives 0 to 5, and adding one makes it a die:

```asm | Five dice
        LI   S0, 4        ; the random number cell
        LI   S1, 5        ; five dice to throw
throw:  LOAD T0, R0, S0   ; a random number
        MODI T0, T0, 6    ; 0 to 5
        ADDI T0, T0, 49   ; the character for 1 to 6
        STORE T0, R0, R0  ; print it
        LI   T0, 32       ; a space
        STORE T0, R0, R0  ; print that too
        DEC  S1           ; one fewer to throw
        BNE  S1, R0, throw ; until all five are done
        BRK               ; stop
```
@output

Purists will point out that 65,536 does not divide evenly by 6, so a few faces are very slightly more likely than the others. The difference is about one part in eleven thousand. If you are playing for that kind of money, please buy a better machine.

## seed | The Same Surprise Twice

Leave the monitor, start the machine afresh, and run the dice program again. You will get the same five dice. The numbers are not really random. Each is worked out from the one before by a fixed rule that does a good job of looking like chance. Where the sequence starts is called the **seed**, and a machine that has just been switched on always starts from the same one.

This is more useful than it sounds. If a game goes wrong, you can play exactly the same game again and watch it go wrong.

To start from somewhere else, store any number in cell 5 at the beginning of your program. The same seed, stored at the beginning, gives the same run. But do it *at the beginning*:

```asm | A seed is not a rewind button
        LI   T0, 4        ; the random number cell
        LI   T1, 5        ; the seed cell
        LI   T2, 7        ; our favourite seed
        STORE T2, R0, T1  ; set it
        LOAD S0, R0, T0   ; draw a number
        STORE T2, R0, T1  ; set the same seed again
        LOAD S1, R0, T0   ; draw another
        BRK               ; stop
```
@after S0 S1

You might expect two equal numbers. The generator's memory is two cells wide, and cell 5 sets only the lower one. The upper one carries on from wherever it had got to. So a seed makes two *runs* alike, but it will not take you back to the start in the middle of one.

## people | Where to Find Real Luck

If you want a different game every time, you need a seed the machine can't predict. Luckily there is something unpredictable attached to it, and it is sitting on the chair. Ask the player to press a key, and count as fast as you can until they do. Nobody can press a key at the same millionth of a second twice:

```asm | Press any key to begin
        LI   T0, 3        ; the "waiting" cell
        LI   T1, 0        ; the count
count:  INC  T1           ; count...
        LOAD T2, R0, T0   ; ...until something is typed
        BEQ  T2, R0, count ; nothing yet
        LI   T0, 2        ; the "input" cell
        LOAD T2, R0, T0   ; take the key, so that nobody else trips over it
        LI   T0, 5        ; the seed cell
        STORE T1, R0, T0  ; the count is our seed
        BRK               ; and now the game can begin
```
@input " "

## pi | Throwing Darts

Chance can even do arithmetic. Draw a square, and inside it a quarter of a circle that just fits. Throw darts at the square without aiming. The share that lands inside the circle is about π divided by 4, so if you count them, you can work out π by being bad at darts:

```asm | Pi, by throwing a thousand darts
        LI   S0, 4        ; the random number cell
        LI   S1, 1000     ; the darts
        LI   S2, 0        ; how many landed inside
        LI   S3, 16384    ; the radius squared: 128 times 128
dart:   LOAD T0, R0, S0   ; a random number...
        SRLI T0, T0, 9    ; ...from 0 to 127: how far across
        LOAD T1, R0, S0   ; and another...
        SRLI T1, T1, 9    ; ...for how far up
        MUL  T0, T0, T0   ; across, squared
        MUL  T1, T1, T1   ; up, squared
        ADD  T0, T0, T1   ; the distance from the corner, squared
        SLTU T0, T0, S3   ; 1 if that is inside the circle
        ADD  S2, S2, T0   ; count it
        DEC  S1           ; one dart fewer
        BNE  S1, R0, dart ; until they are all thrown
        SLLI RV0, S2, 2   ; four times the darts inside, out of a thousand
        BRK               ; stop
```
@after S2 RV0
@steps

The answer is in thousandths, and π is 3142 of those, so we are about three per cent out. More darts would help, slowly. It isn't a good way of finding π, but it is a very good way of finding out whether your random numbers are any use.

Notice the SRLI by 9. It keeps the *top* seven bits of each number. We could have used MODI by 128, which keeps the bottom seven. With some random number generators the bottom bits are less random than they look, so taking from the top is a good habit.

## chance-exercises | Exercises

1. Throw two dice a thousand times and count how often they add up to seven. How many would you expect?
2. Write a program that thinks of a number from 1 to 100 and answers your guesses with `<` or `>`. The `read` routine from Chapter 15 will do half the work.
3. Shuffle the numbers 0 to 51 in memory. Walk through them once, and swap each with a randomly chosen one that you have not passed yet.
4. Throw 10,000 darts. Can you still print the answer without going over 65,535?

# 17 | The Text Screen

@epigraph Forty columns are sufficient for any thought worth having on a Tuesday. -- from the fault-finding guide

## screen | A Thousand Cells

The terminal prints one character after another and never looks back. The **text screen** is different. It is a grid of 40 columns and 25 rows, and you can write anywhere on it, in any order, in colour.

The grid lives in bank 0, from offset 32. It has exactly a thousand cells, one for each character, row by row. To find a place on the screen, multiply the row by 40, add the column, and add 32. Rows and columns are counted from zero.

Four steps put something on it:

1. Store 2 in cell 6, to choose the text screen.
2. Store 3 in cell 8, to turn it on and wipe it clean.
3. Store your characters in the grid.
4. Store 1 in cell 9, to show them.

```asm | Hello, in the middle
DATA 1:0200 "RIPPLE", 0    ; the text
        LI   GP, 1        ; our data lives in bank 1
        LI   T0, 6        ; the "mode" cell
        LI   T1, 2        ; mode 2 is the text screen
        STORE T1, R0, T0  ; choose it
        LI   T0, 8        ; the "control" cell
        LI   T1, 3        ; 1 for on, plus 2 for clear
        STORE T1, R0, T0  ; a clean page
        LI   A0, 0x0200   ; where the text starts
        LI   A1, 529      ; row 12, column 17: 12 times 40, plus 17, plus 32
next:   LOAD T0, GP, A0   ; the next letter
        BEQ  T0, R0, show ; no more
        ORI  T0, T0, 0x1A00 ; yellow on dark blue (see below)
        STORE T0, R0, A1  ; put it on the screen
        INC  A0           ; the next letter
        INC  A1           ; the next place
        BEQ  R0, R0, next ; go round again
show:   LI   T0, 9        ; the "show" cell
        LI   T1, 1        ; anything but zero will do
        STORE T1, R0, T0  ; show the screen
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
```
@press
@screen

The last four lines wait for a key. Without them the BRK would arrive at once, the monitor would want its screen back, and you would see your work for about a thousandth of a second. Every program in this manual that shows you something waits like this.

Nothing appears until the fourth step. You can spend as long as you like arranging the screen, and the person in front of it sees only the finished page. Until you show it again, they go on seeing the old one. That is why well-written programs don't flicker.

## colours | Sixteen Colours

A character needs only the lower half of its cell. The upper half holds the colours, as two hex digits: the first is the background, and the second is the character itself.

| Digit | Colour | Digit | Colour |
| --- | --- | --- | --- |
| `0` | black | `8` | red |
| `1` | dark blue | `9` | orange |
| `2` | dark purple | `A` | yellow |
| `3` | dark green | `B` | green |
| `4` | brown | `C` | blue |
| `5` | dark grey | `D` | indigo |
| `6` | light grey | `E` | pink |
| `7` | white | `F` | peach |

So in `1A52` the background is `1`, dark blue; the character is `A`, yellow; and `52` is the letter R. Reading a cell of the text screen is a good way to find out that you have become fluent in hex.

>! If you store a plain character, the colour half is `00`. That is black on black. Your text is there, it is correct, and nobody will ever see it. If the screen stays dark, check the colours before you check anything else.

This program puts all sixteen colours on the screen, each with its own digit:

```asm | The paint chart
DATA 1:0300 "0123456789ABCDEF"    ; the digits
        LI   GP, 1        ; our data lives in bank 1
        LI   T0, 6        ; the "mode" cell
        LI   T1, 2        ; the text screen
        STORE T1, R0, T0  ; choose it
        LI   T0, 8        ; the "control" cell
        LI   T1, 3        ; 1 for on, plus 2 for clear
        STORE T1, R0, T0  ; turn it on, and wipe it
        LI   S0, 0        ; start with colour 0
row:    ADDI T0, S0, 0x0300 ; its digit, in the table
        LOAD T0, GP, T0   ; as a character
        ORI  T0, T0, 0x0700 ; white on black
        ADDI T1, S0, 4    ; the first bar is on row 4
        MULI T1, T1, 40   ; find the start of the row
        ADDI T1, T1, 40   ; plus 32, plus column 8
        STORE T0, R0, T1  ; put the digit there
        ADDI T1, T1, 2    ; leave a gap
        SLLI T2, S0, 12   ; our colour, as a background
        LI   T3, 20       ; the bar is twenty cells long
bar:    STORE T2, R0, T1  ; one cell of it: a colour, and no character
        INC  T1           ; move right
        DEC  T3           ; one fewer to do
        BNE  T3, R0, bar  ; until the bar is finished
        INC  S0           ; the next colour
        LI   T3, 16       ; there are sixteen
        BNE  S0, T3, row  ; until they are all done
        LI   T0, 9        ; the "show" cell
        LI   T1, 1        ; anything but zero
        STORE T1, R0, T0  ; show the screen
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
```
@press
@screen

Colour `0` is there too. You will have to take our word for it.

Storing 2 in the control cell clears the grid, and storing 3 does both jobs at once. Clearing sets all thousand cells to zero, but as always, nobody sees it until you show the screen. The control cell will turn the screen on, but not off. For that, store 0 in the mode cell.

## memory-screen | The Screen Remembers

The grid is ordinary memory, so you can load from it as well. A game does not need a separate map of where the walls are. It can look at the screen, just as the player does. To scroll the screen up, copy rows 1 to 24 over rows 0 to 23 and clear the last one.

You can also use the text screen as a window onto something else. Cells 32 to 1031 don't know that they are a screen. If you keep a table there, you can watch your program working on it. As a way of finding mistakes, it is underrated, and quite pretty.

## text-exercises | Exercises

1. What offset is row 24, column 39? Why is that a reassuring answer?
2. Write a subroutine that prints a piece of text at a given row and column, in a given colour. It needs four arguments, and there are four `A` registers, which is not a coincidence.
3. Draw a border round the whole screen.
4. Fill the screen with random characters in random colours. Then do it again and again. How would you stop?
5. Write the scrolling subroutine. In which direction must you copy, and why?

# 18 | Pixels

@epigraph The colours are real. The picture is up to you. -- from the demonstration cassette

## colour | One Cell, One Dot

A picture is a grid of dots, called **pixels**, and on this machine each pixel is one cell. The cell holds a colour, made of red, green and blue light in different strengths. Sixteen bits don't divide evenly by three, so red and blue get five bits each and green, which the eye notices most, gets six:

```text
bit   15 14 13 12 11   10  9  8  7  6  5    4  3  2  1  0
       red: 0 to 31      green: 0 to 63     blue: 0 to 31
```

To mix a colour, shift each part into place and OR them together. Or pick one that somebody has already mixed:

| Cell | Colour | Cell | Colour |
| --- | --- | --- | --- |
| `0000` | black | `FFFF` | white |
| `F800` | red | `07FF` | cyan |
| `07E0` | green | `F81F` | magenta |
| `001F` | blue | `FFE0` | yellow |

Unlike the text screen, pixels have no shapes to help you. If you want a letter, you have to draw it.

## mode3 | The Small Picture

Mode 3 keeps its picture in bank 0, where the text screen was. You choose the size yourself, up to 255 across and 255 down, as long as the whole thing is no more than {{pixels}} pixels. The size goes in cell 16, with the width in the upper half and the height in the lower.

>! Set the size *before* you choose the mode. If the machine is asked for a picture with no size, or one that does not fit, it stops and needs a RESET.

While mode 3 is on, the pictures lie over the first part of bank 0 like a sheet over furniture. The text screen and the monitor's belongings are still underneath, and they are uncovered again when your program stops.

There are really two pictures, one after the other. The **front** one starts at offset 32, and is what people are looking at. The **back** one follows it, and is the one you draw on. Storing anything but zero in cell 9 makes them change places:

```asm | A carpet
        LI   T0, 16       ; the "size" cell
        LI   T1, 0x4040   ; 64 across and 64 down
        STORE T1, R0, T0  ; set the size first
        LI   T0, 6        ; the "mode" cell
        LI   T1, 3        ; mode 3 is the small picture
        STORE T1, R0, T0  ; choose it
        LI   A0, 4128     ; the back picture: 32, plus 64 times 64
        LI   T3, 64       ; the width, and the height
        LI   S0, 0        ; start at the top row
row:    LI   S1, 0        ; start at the left edge
dot:    XOR  T0, S0, S1   ; mix the row with the column
        SLLI T0, T0, 5    ; that is the green
        SRLI T1, S1, 1    ; the column, from 0 to 31...
        SLLI T1, T1, 11   ; ...is the red
        OR   T0, T0, T1   ; add it
        SRLI T1, S0, 1    ; the row, from 0 to 31, is the blue
        OR   T0, T0, T1   ; add that
        STORE T0, R0, A0  ; draw the pixel
        INC  A0           ; the next pixel
        INC  S1           ; one to the right
        BNE  S1, T3, dot  ; until the row is full
        INC  S0           ; one down
        BNE  S0, T3, row  ; until the picture is full
        LI   T0, 9        ; the "show" cell
        LI   T1, 1        ; anything but zero
        STORE T1, R0, T0  ; change the pictures over
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
```
@press
@screen
@steps

Nobody designed that pattern. It is what XOR looks like. Try AND and OR in its place.

We walked through the picture in the order it lies in memory, so the program could simply add one to `A0` each time. To reach a particular pixel directly, multiply its row by the width, add its column, and add the offset where the back picture starts.

## swap | Where Did the Red One Go?

Changing the pictures over is quick, and the person watching never sees a half-finished drawing. But there is a catch, and everybody is caught by it once. This program draws a red dot and shows it. Then it adds a green dot and shows that:

```asm | Two dots, allegedly
        LI   T0, 16       ; the "size" cell
        LI   T1, 0x1008   ; 16 across and 8 down
        STORE T1, R0, T0  ; set it
        LI   T0, 6        ; the "mode" cell
        LI   T1, 3        ; the small picture
        STORE T1, R0, T0  ; choose it
        LI   T0, 9        ; the "show" cell
        LI   T1, 0xF800   ; red
        LI   T2, 228      ; back picture, row 4, column 4
        STORE T1, R0, T2  ; draw a red dot
        STORE T1, R0, T0  ; show it
        LI   T1, 0x07E0   ; green
        LI   T2, 235      ; back picture, row 4, column 11
        STORE T1, R0, T2  ; add a green dot
        STORE T1, R0, T0  ; show it
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
```
@press
@screen

The red dot was drawn on one picture. Then the pictures changed places, and the green dot was drawn on the *other* one, which had never heard of it.

After each change, what you have in front of you is the picture from *two* shows ago. Either draw everything afresh each time, or draw each change twice. Most games do the first.

You can't cheat by drawing on the front picture. Anything you store there is ignored.

## sunset | Something to Look At

This is the longest program so far, but there is nothing new in it. It works out a colour for each row, and a different colour for anything inside a circle:

```asm | Sunset
        LI   T0, 16       ; the "size" cell
        LI   T1, 0x6040   ; 96 across and 64 down
        STORE T1, R0, T0  ; set it
        LI   T0, 6        ; the "mode" cell
        LI   T1, 3        ; the small picture
        STORE T1, R0, T0  ; choose it
        LI   A0, 6176     ; the back picture: 32, plus 96 times 64
        LI   S3, 48       ; the horizon is at row 48
        LI   S0, 0        ; start at the top
row:    LI   S2, 0x194B   ; a dark blue, for the sea
        BGE  S0, S3, line ; below the horizon, that is all there is
        SRLI T0, S0, 2    ; the sky: red grows...
        ADDI T0, T0, 16   ; ...from 16...
        SLLI S2, T0, 11   ; ...towards the horizon
        SLLI T0, S0, 5    ; green grows from nothing
        OR   S2, S2, T0   ; add it
        SRLI T0, S0, 1    ; and blue...
        LI   T1, 24       ; ...begins at 24...
        SUB  T0, T1, T0   ; ...and fades away
        OR   S2, S2, T0   ; add that
line:   LI   S1, 0        ; start at the left
dot:    MOVE T0, S2       ; the colour of this row
        BGE  S0, S3, draw ; the sun does not shine under water
        ADDI T1, S1, -48  ; how far are we from the middle of the sun?
        MUL  T1, T1, T1   ; across, squared
        ADDI T2, S0, -44  ; and up or down...
        MUL  T2, T2, T2   ; ...squared
        ADD  T1, T1, T2   ; the distance, squared
        LI   T2, 400      ; the radius is 20, and 20 times 20 is 400
        BGE  T1, T2, draw ; outside the sun
        LI   T0, 0xFFE0   ; inside: yellow
draw:   STORE T0, R0, A0  ; draw the pixel
        INC  A0           ; the next pixel
        INC  S1           ; one to the right
        LI   T1, 96       ; the width
        BNE  S1, T1, dot  ; until the row is full
        INC  S0           ; one down
        LI   T1, 64       ; the height
        BNE  S0, T1, row  ; until the picture is full
        LI   T0, 9        ; the "show" cell
        STORE T0, R0, T0  ; nine is not zero, so it will do
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
```
@press
@screen
@steps

The circle comes from the same idea as the darts in Chapter 16. Notice that we never worry about whether the distances are negative. Minus three times minus three is nine, and the multiplication gets that right without being told.

Both of these pictures are small. Mode 4 is for larger ones, kept anywhere in memory, and it is reached through the mailbox in Chapter 20.

## pixel-exercises | Exercises

1. Mix a light grey. What happens if red, green and blue all get the same number?
2. Draw a white diagonal line across a 64 by 64 picture.
3. Repair "Two dots, allegedly" so that both dots are showing at the end.
4. Put the sun's reflection in the sea. A column of pixels where the row XOR something is odd will look surprisingly like water.
5. Pick random points and draw a pixel at each, in a random colour, for ever. Remember the two pictures.

# 19 | The Disk

@epigraph Everything else forgets when you switch it off. -- label on the disk drive

## disk | Blocks and Positions

The disk keeps what you give it after the power has gone. It is divided into 65,536 **blocks** of 32,768 cells each. That is two thousand million cells, and you will find a way to fill it.

Four cells of bank 0 run the whole thing:

| Cell | Name | What it does |
| --- | --- | --- |
| 17 | Block | store here to choose a block |
| 18 | Position | store here to choose a place in the block |
| 19 | Data | load here to read a cell, store here to write one |
| 20 | Control | commit, and find out how things stand |

Each time you read or write through cell 19, the position moves on by one. So you set the block and the position once, and then simply read or write one cell after another. It is like a tape recorder, except that rewinding is instant.

## commit | Making It Stick

Writing to the disk is not quite the end of it. What you write is held in a waiting room, and goes onto the disk itself when you **commit** it, by storing 4 in cell 20. Until then, nothing is promised.

Cell 20 also tells you how things stand. Load it, and look at the bits:

| Value | When you load it | When you store it |
| --- | --- | --- |
| 1 | the disk is busy | |
| 2 | this block has changes that are not committed | |
| 4 | | commit this block |
| 8 | | commit every block that needs it |
| 16 | something went wrong | forget that something went wrong |

This program writes some text to the disk, commits it, goes back to the beginning and reads it again:

```asm | Remember me
DATA 1:0200 "REMEMBER ME", 0 ; the text to save
        LI   GP, 1        ; our data lives in bank 1
        LI   T0, 17       ; the "block" cell
        LI   T1, 5        ; block 5, for no particular reason
        STORE T1, R0, T0  ; choose it
        LI   T0, 18       ; the "position" cell
        STORE R0, R0, T0  ; start at position 0
        LI   T1, 19       ; the "data" cell
        LI   A0, 0x0200   ; where the text starts
save:   LOAD T2, GP, A0   ; the next letter
        STORE T2, R0, T1  ; write it to the disk
        INC  A0           ; move along
        BNE  T2, R0, save ; until we have written the zero
        LI   T3, 20       ; the "control" cell
        LOAD S0, R0, T3   ; how do things stand?
        LI   T2, 4        ; commit this block
        STORE T2, R0, T3  ; do it
        LOAD S1, R0, T3   ; and how do things stand now?
        STORE R0, R0, T0  ; rewind to position 0
back:   LOAD T2, R0, T1   ; read a letter from the disk
        BEQ  T2, R0, done ; the zero marks the end here as well
        STORE T2, R0, R0  ; print it
        BEQ  R0, R0, back ; and the next
done:   BRK               ; stop
```
@output "REMEMBER ME"
@after S0=2 S1=0

`S0` was 2, for "changes not committed". `S1` was 0, for "all is well".

>! The disk reads back what is in the waiting room, so your program will look as if it works even if you forget to commit. You will find out the next time you switch on.

Two smaller warnings. If you run off the end of a block, the disk does not move on to the next one. It reads zeros, and what you write there is thrown away. You have to change blocks yourself. And cells 17 and 18 can't be read: they always load as 0. If you need to know where you are, keep count.

## programs-disk | Keeping a Program

An instruction is four cells, and the disk keeps cells. So a program can be saved like anything else. LOADC fetches an instruction, and four STOREs write it out. To bring it back, four LOADs and a STORC:

```asm | Saving a subroutine, and loading it somewhere else
        LI   T0, 17       ; the "block" cell
        LI   T1, 1        ; block 1
        STORE T1, R0, T0  ; choose it
        LI   T0, 18       ; the "position" cell
        STORE R0, R0, T0  ; start at the beginning
        LI   T1, 19       ; the "data" cell
        LI   T2, twice    ; the first instruction to save
        LI   T3, end      ; stop when we get here
save:   LOADC R0, PCB, T2 ; fetch an instruction
        STORE X0, R0, T1  ; write the opcode
        STORE X1, R0, T1  ; and the first operand
        STORE X2, R0, T1  ; and the second
        STORE X3, R0, T1  ; and the third
        INC  T2           ; the next instruction
        BNE  T2, T3, save ; until they are all saved
        LI   T2, 20       ; the "control" cell
        LI   T3, 4        ; commit
        STORE T3, R0, T2  ; now it is really on the disk
        STORE R0, R0, T0  ; rewind
        LI   T2, 0x1000   ; we will load it at 1:1000
        LI   T3, 0x1002   ; and it is two instructions long
load:   LOAD X0, R0, T1   ; read the opcode
        LOAD X1, R0, T1   ; and the first operand
        LOAD X2, R0, T1   ; and the second
        LOAD X3, R0, T1   ; and the third
        STORC R0, PCB, T2 ; write the instruction
        INC  T2           ; the next one
        BNE  T2, T3, load ; until they are all loaded
        LI   A0, 21       ; the number to double
        JAL  RA, 1, 0x1000 ; call the copy that came from the disk
        BRK               ; stop
twice:  ADD  RV0, A0, A0  ; the subroutine: twice the argument
        RET               ; go back
end:                      ; one past the last instruction
```
@after RV0=42
@code 1:1000-1001

The four LOADs look identical apart from the register, and each brings back something different. That is the moving position at work.

We have cheated in one place: the program knows that there are two instructions to load. A proper loader would write the number of instructions at the beginning of the block, and read it back first. Which is exactly the sort of improvement we like to leave to the reader.

## disk-exercises | Exercises

1. Write that proper loader.
2. Write a program that counts how many times it has been run, and keeps the count on the disk.
3. Save the picture from "Sunset", and write a second program that shows it.
4. Use the first block as a table of contents, with a name and a block number for each thing you have saved. Congratulations, you have invented the filing system.

# 20 | The Mailbox

@epigraph Please allow one instruction for delivery. -- from the order form

## forms | Filling In a Form

Cells 0 to 26 each do one simple thing. Some jobs need more than one number. To show a large picture, the machine has to be told its width, its height, which bank it is in and where it starts. There aren't enough magic cells for all of that, so there is a **mailbox**.

You fill in a form, somewhere in ordinary memory. You tell the mailbox where the form is. Then you post it, and the answer is written back on the same form.

| Cell | Name | What it does |
| --- | --- | --- |
| 27 | Form bank | store the bank your form is in |
| 28 | Form offset | store the offset where it starts |
| 29 | Post | store a command number, and the job is done |
| 30 | Receipt | load it to see how the job went: 0 means well |
| 31 | Edition | always 1, for the first edition of these rules |

Every form begins with the same two cells. The first is the edition of the rules, which is 1. The second is how many cells the form has, counting these two. The rest depends on the job.

Command 2 is a good one to start with. It asks the machine what it can do. The form has four cells, and you leave the last two blank, to be filled in:

```asm | What can you do?
DATA 1:0000 1, 4, 0, 0    ; a form: edition 1, four cells, two blanks
        LI   GP, 1        ; our forms live in bank 1
        LI   T0, 27       ; the "form bank" cell
        STORE GP, R0, T0  ; the form is in bank 1
        LI   T0, 28       ; the "form offset" cell
        STORE R0, R0, T0  ; at offset 0
        LI   T0, 29       ; the "post" cell
        LI   T1, 2        ; command 2: what can you do?
        STORE T1, R0, T0  ; post it
        LI   T0, 30       ; the "receipt" cell
        LOAD RV0, R0, T0  ; did it go well?
        LI   T0, 3        ; the last cell of the form
        LOAD RV1, GP, T0  ; how many keys could a keyboard have?
        BRK               ; stop
```
@after RV0=0 RV1=256
@memory 1:0000-0003 | The form, as it came back

The job is finished before the next instruction begins. There is no waiting about, and no need to keep looking at the receipt until it changes.

The third cell of the form is a set of bits, one for each thing this machine can do. If you write programs for other people's machines, look at it before you rely on something:

| Bit | Ability | Bit | Ability |
| --- | --- | --- | --- |
| `0001` | large pictures | `0100` | music |
| `0002` | the beat (see Chapter 21) | `0200` | moving data to and from the disk |
| `0004` | key and pointer events | `0400` | moving data in memory |
| `0008` | keys being held down | `0800` | moving data into code memory |
| `0010` | keys between beats | `1000` | stopwatch and calendar |
| `0020` | network | `2000` | resting |
| `0040` | pointer | `4000` | terminal size |
| `0080` | sound | `8000` | luck of the highest quality |

Sound, music, networking and the higher class of luck are described in supplements to this manual.

## receipts | Reading the Receipt

Always look at the receipt. If it isn't zero, the job was not done. These are the ones you are likely to see:

| Receipt | Meaning |
| --- | --- |
| 0 | done |
| 1 | no such command |
| 2 | wrong edition in the first cell |
| 3 | the form is filled in wrongly |
| 4 | it mentions memory that does not exist, or the magic cells |
| 5 | the screen is in the wrong mode |
| 6 | too many keys were pressed before you looked |
| 7 | this machine can't do that |
| 10 | the equipment itself failed |

Posting a form takes eight instructions, so it deserves a subroutine. `ask` takes a command in `A0` and the offset of a form in `A1`, and hands back the receipt. We will use it for the rest of this part. To try it out, here are one correct form and three mistakes:

```asm | Three ways to get it wrong
DATA 1:0000 1, 4, 0, 0    ; a correct form
DATA 1:0010 2, 4, 0, 0    ; the wrong edition
DATA 1:0020 1, 5, 0, 0, 0 ; the wrong length
        LI   GP, 1        ; our forms live in bank 1
        LI   A0, 2        ; what can you do?
        LI   A1, 0x0000   ; on the correct form
        CALL ask          ; post it
        MOVE S0, RV0      ; keep the receipt
        LI   A0, 99       ; a command nobody has thought of
        CALL ask          ; post it
        MOVE S1, RV0      ; keep the receipt
        LI   A0, 2        ; a proper command again...
        LI   A1, 0x0010   ; ...on the wrong edition
        CALL ask          ; post it
        MOVE S2, RV0      ; keep the receipt
        LI   A1, 0x0020   ; and the form of the wrong length
        CALL ask          ; post it
        MOVE S3, RV0      ; keep the receipt
        BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@after S0=0 S1=1 S2=2 S3=3

## porter | The Porter

Copying a thousand cells with LOAD and STORE takes several thousand instructions. The mailbox will do it for one. Two commands move data about in memory, and they use the same form of twelve cells:

| Cell | Fill (command `0303`) | Copy (command `0302`) |
| --- | --- | --- |
| 0, 1 | 1 and 12 | 1 and 12 |
| 2, 3 | the number to fill with, and 0 | bank and offset to copy from |
| 4, 5 | bank and offset to fill | bank and offset to copy to |
| 6, 7 | how many cells: low and high | how many cells: low and high |
| 8 to 11 | 0 | 0 |

The count is a two-cell number, the low cell first, as in Chapter 8. You may move up to 32,768 cells at a time. If the two places overlap, the copy still comes out right, which is more than can be said for most people's first attempt at writing one.

```asm | A thousand cells in one go
DATA 1:0000 1, 12, 0x3B2A, 0, 0, 32, 1000, 0, 0, 0, 0, 0 ; green stars on dark green, at 0:0020
        LI   GP, 1        ; our forms live in bank 1
        LI   T0, 6        ; the "mode" cell
        LI   T1, 2        ; the text screen
        STORE T1, R0, T0  ; choose it
        LI   T0, 8        ; the "control" cell
        LI   T1, 1        ; on
        STORE T1, R0, T0  ; turn it on
        LI   A0, 0x0303   ; command: fill
        LI   A1, 0x0000   ; the form above
        CALL ask          ; post it
        LI   T0, 9        ; the "show" cell
        STORE T0, R0, T0  ; show the screen
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@press
@after RV0=0
@screen
@steps

## bigpicture | The Large Picture

Mode 4 lifts the limits of mode 3. The picture may be any size and may live in any bank, and there is no back picture and no front one. You draw wherever you like. When you are ready, you post a form, and the machine takes a copy and shows it. Your drawing stays as it was, and you can go on adding to it. No more lost red dots.

The command is 1, and the form has eight cells:

| Cell | What goes in it |
| --- | --- |
| 0, 1 | 1 and 8 |
| 2, 3 | width and height |
| 4 | the distance from one row to the next, usually the same as the width |
| 5, 6 | bank and offset of the first pixel |
| 7 | 0 |

A picture 320 pixels wide and 200 high is 64,000 cells. Here is one that fills bank 2 from end to end:

```asm | Ripples
DATA 1:0000 1, 8, 320, 200, 320, 2, 0, 0 ; a picture: 320 by 200, starting at 2:0000
        LI   GP, 1        ; our forms live in bank 1
        LI   T0, 6        ; the "mode" cell
        LI   T1, 4        ; mode 4 is the large picture
        STORE T1, R0, T0  ; choose it
        LI   A2, 2        ; the picture's bank
        LI   A3, 0        ; the first pixel
        LI   S0, 0        ; start at the top
row:    ADDI S2, S0, -100 ; how far from the middle, up or down?
        MUL  S2, S2, S2   ; squared
        LI   S1, 0        ; start at the left
dot:    ADDI T0, S1, -160 ; how far from the middle, across?
        MUL  T0, T0, T0   ; squared
        ADD  T0, T0, S2   ; the distance from the middle, squared
        SRLI T0, T0, 6    ; make it change more slowly
        ANDI T0, T0, 31   ; 0 to 31, over and over again: this is the blue
        SLLI T1, T0, 6    ; twice as much green
        OR   T0, T0, T1   ; mix them
        STORE T0, A2, A3  ; draw the pixel
        INC  A3           ; the next pixel
        INC  S1           ; one to the right
        LI   T1, 320      ; the width
        BNE  S1, T1, dot  ; until the row is full
        INC  S0           ; one down
        LI   T1, 200      ; the height
        BNE  S0, T1, row  ; until the picture is full
        LI   A0, 1        ; command: show a picture
        LI   A1, 0x0000   ; the form above
        CALL ask          ; post it
        LI   T0, 2        ; the terminal's "input" cell
look:   LOAD T1, R0, T0   ; has a key been pressed?
        BEQ  T1, R0, look ; not yet: leave it on the screen
        BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@press
@after RV0=0
@screen
@steps

Given the name on the front of the machine, it seemed only right.

## commands | What Else Is in the Catalogue

| Command | Job | Cells in the form |
| --- | --- | --- |
| 1 | Show a large picture | 8 |
| 2 | What can you do? | 4 |
| 3 | Wait for the next beat | 8 |
| 4 | What time is it? | 8 |
| 5 | Collect key and pointer events | 10 |
| 6 | Which keys are down, and where is the pointer? | 28 |
| 7 | Set how the pointer moves | 4 |
| 8 | Read the stopwatch | 10 |
| 9 | Read the calendar | 10 |
| 10 | Rest for a moment | 4 |
| `0300`, `0301` | Move data from and to the disk | 12 |
| `0302`, `0303` | Copy and fill memory | 12 |
| `0304` | How much memory is there? | 8 |
| `0400` | Work the tape recorder | 4 |

Commands 3 to 10 belong to the next chapter. All the forms are laid out in full at the back.

>* There is only one mailbox. If two parts of a program are using it, let one finish before the other begins. This sounds obvious now. It will be less obvious in Chapter 22.

## recorder | The Tape Recorder Again

The two programs that save and load are programs like any other. They talk to the recorder through the mailbox, and so can you.

The form for command `0400` has four cells. The third says what to do, and the fourth holds a number from 0 to 255, on its way to the tape or from it:

| Third cell | What happens |
| --- | --- |
| 0 | how are things? The answer is a set of bits, listed in Appendix D |
| 1 | start the motor, to play |
| 2 | start the motor, to record |
| 3 | stop the motor |
| 4 | fetch the next number |
| 5 | record a number |

The recorder is the first thing in this chapter that makes you wait. The machine carries out a great many instructions between one number and the next. If nothing has arrived yet, the receipt says 8, for "not now", and you ask again.

This program listens to the first four numbers on a tape and prints them. To try it, put in the cassette with the first sum on it, rewind, and press PLAY:

```asm | What does it say at the beginning?
DATA 1:0000 1, 4, 0, 0    ; a form: what to do, and a number
        LI   GP, 1        ; our form lives in bank 1
        LI   T0, 27       ; the "form bank" cell
        STORE GP, R0, T0  ; the form is in bank 1
        LI   T0, 28       ; the "form offset" cell
        STORE R0, R0, T0  ; at offset 0
        LI   S0, 4        ; four numbers to fetch
        LI   A0, 1        ; motor on, to play
        CALL tape         ; off we go
hear:   LI   A0, 4        ; fetch a number
        CALL tape         ; wait until it arrives
        STORE RV1, R0, R0 ; print it
        DEC  S0           ; one fewer to go
        BNE  S0, R0, hear ; until we have four
        LI   A0, 3        ; motor off
        CALL tape         ; thank you
        BRK               ; stop
tape:   LI   T0, 2        ; the third cell of the form
        STORE A0, GP, T0  ; what to do
        LI   T0, 29       ; the "post" cell
        LI   T1, 0x0400   ; command: work the recorder
        STORE T1, R0, T0  ; post it
        LI   T0, 30       ; the "receipt" cell
        LOAD RV0, R0, T0  ; what does it say?
        LI   T1, 8        ; "not now"?
        BEQ  RV0, T1, tape ; then ask again
        LI   T0, 3        ; the fourth cell of the form
        LOAD RV1, GP, T0  ; the number
        RET               ; hand it back
```
@tape
@output "RIT1"
@after RV0=0

Every recording made by the monitor begins with these four characters. They stand for Ripple I, Tape, first edition. Without them, the loader would have no way of telling a program from a string quartet.

If the receipt is anything else, such as 12 because nobody pressed PLAY, this program takes no notice and prints nonsense. A better one would look.

## mailbox-exercises | Exercises

1. Use command `0304` to find out how much memory your machine has. The form has eight cells, all blank after the first two. The memory comes back as a two-cell number in cells 2 and 3.
2. Scroll the text screen up one row with a single copy.
3. Make the colours in "Ripples" warm instead of cool.
4. What receipt do you get if you post a picture form while the screen is in mode 2?
5. After the four characters come four numbers of two halves each, low half first: the label you filled in for the first recording. Print them in hexadecimal.
6. Show a picture 160 pixels wide, taken from the middle of the 320-pixel one, without copying anything. Two cells of the form are all you need to change. (Cell 4 is not one of them. Why not?)

# 21 | Keys, Pointer and Time

@epigraph The machine will wait for you. It has nothing else on. -- from the owner's questionnaire

## beat | The Beat

A game that moves something a little on every trip round a loop will run as fast as the machine can go, which is far too fast. What it needs is a steady beat to keep time to.

Command 3 supplies one. It waits for the next beat, and then comes back. There are 35 beats in a second. The form has eight cells, and the machine fills in the last six:

| Cell | What comes back |
| --- | --- |
| 0, 1 | 1 and 8, as always |
| 2, 3 | how many beats so far: low and high |
| 4, 5 | the same thing in thousandths of a second: low and high |
| 6 | beats per second |
| 7 | 0 |

```asm | One second, please
DATA 1:0000 1, 8, 0, 0, 0, 0, 0, 0 ; a form for the clock
        LI   GP, 1        ; our forms live in bank 1
        LI   S0, 35       ; beats to wait
        LI   A1, 0x0000   ; the form
beat:   LI   A0, 3        ; command: wait for the next beat
        CALL ask          ; post it
        DEC  S0           ; one fewer to go
        BNE  S0, R0, beat ; until they have all gone by
        LI   T0, 2        ; the "beats so far" cell of the form
        LOAD S1, GP, T0   ; fetch it
        LI   T0, 4        ; the "thousandths" cell
        LOAD S2, GP, T0   ; fetch that
        BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@after S1=35 S2=1000

Command 4 uses the same form, and tells you the time without waiting.

This clock has an unusual habit: it moves only when you ask for a beat. If your program goes away for a minute to think, the clock stands still, and when you come back you are on the very next beat. Nothing has been missed. A slow program makes the game slow, but never makes it jump.

If you need to know about time in the real world, there are two other commands. Command 8 is a **stopwatch**, counting from the first time you look at it. Command 9 is a **calendar**, counting seconds from the start of 1970, for reasons that seemed good to somebody. Both use a form of ten cells. The seconds come back in cells 2 to 5, lowest first, and the fraction of a second, in thousand-millionths, in cells 6 and 7.

And if you have nothing to do, command 10 rests for up to ten thousandths of a second. The form has four cells: 1, 4, how long, and 0. It makes no difference to your program, but the rest of the household may notice that the fan has stopped.

## held | Which Keys Are Down?

The terminal tells you which *characters* were typed. A game wants to know which *keys* are being held down at this moment. That is command 6, whose form has 28 cells:

| Cell | What comes back |
| --- | --- |
| 0, 1 | 1 and 28 |
| 2 | 1 if some events were lost |
| 3, 4 | the number of the latest event |
| 5 | how the pointer moves: 0 or 1 |
| 6 | which pointer buttons are down, one bit each |
| 7 | where the pointer is: 4 if it is over the picture, plus 8 if the picture is being attended to, plus 16 if it can't leave |
| 8, 9 | pointer: how far across, low and high |
| 10, 11 | pointer: how far down, low and high |
| 12 to 27 | the keys: sixteen cells of sixteen bits |

That makes 256 bits, one for each key a keyboard could possibly have. Every key has a number, which belongs to the key and not to the letter printed on it:

| Key | Number | Key | Number |
| --- | --- | --- | --- |
| A to Z | 4 to 29 | Right | 79 |
| 1 to 9, then 0 | 30 to 39 | Left | 80 |
| Return | 40 | Down | 81 |
| Escape | 41 | Up | 82 |
| Space | 44 | Shift (left, right) | 225, 229 |

To look up a key, shift its number right by 4. That gives the cell, counting from cell 12. The lowest four bits of the number say which bit of that cell. You will find the subroutine in the program at the end of the chapter.

>! The whole keyboard is reported while a picture is on the screen, in mode 3 or 4. With the text screen you get only the arrow keys, `Z` and `X`, and as short taps. For anything else in text mode, read characters from the terminal.

## events | What Just Happened?

If a key goes down and up again between two looks, you will never know. For most games that doesn't matter. For typing it does. Command 5 gives you a list of everything that happened, in order, and nothing is missed. The form has ten cells:

| Cell | What goes in it, or comes back |
| --- | --- |
| 0, 1 | 1 and 10 |
| 2 | how many events you have room for, from 1 to 64 |
| 3, 4 | bank and offset where they should be put |
| 5 | *comes back:* how many there were |
| 6 | *comes back:* 1 if some were lost |
| 7, 8 | *comes back:* the number of the latest event |
| 9 | 0 |

Each event takes up 20 cells. These are the ones you will use most:

| Cell | In every event |
| --- | --- |
| 0 | what happened: 1 is a key, 2 the pointer moved, 3 a button, 4 the wheel |
| 1 | bits: 1 means it went down (if not, it came up) |
| 2 | which key or button |
| 8, 10 | where the pointer was: across, and down |

The rest are at the back. This program writes down the letters you press, and stops at Escape:

```asm | Taking dictation
DATA 1:0000 1, 8, 0, 0, 0, 0, 0, 0          ; a form for the clock
DATA 1:0010 1, 10, 1, 1, 0x0100, 0, 0, 0, 0, 0 ; a form for events: one at a time, please, at 1:0100
        LI   GP, 1        ; our forms live in bank 1
beat:   LI   A0, 3        ; command: wait for the next beat
        LI   A1, 0x0000   ; the clock form
        CALL ask          ; post it
more:   LI   A0, 5        ; command: what just happened?
        LI   A1, 0x0010   ; the events form
        CALL ask          ; post it
        LI   T0, 0x0015   ; cell 5 of that form: how many?
        LOAD T0, GP, T0   ; fetch it
        BEQ  T0, R0, beat ; nothing more: wait for the next beat
        LI   T0, 0x0100   ; cell 0 of the event: what was it?
        LOAD T1, GP, T0   ; fetch it
        LI   T2, 1        ; 1 is a key
        BNE  T1, T2, more ; something else: ignore it
        INC  T0           ; cell 1: the bits
        LOAD T1, GP, T0   ; fetch them
        ANDI T1, T1, 1    ; did it go down?
        BEQ  T1, R0, more ; no, it came up: ignore it
        INC  T0           ; cell 2: which key?
        LOAD T1, GP, T0   ; fetch it
        LI   T2, 41       ; the Escape key
        BEQ  T1, T2, done ; that means stop
        ADDI T1, T1, 61   ; key 4 is A, and A is character 65
        STORE T1, R0, R0  ; print it
        BEQ  R0, R0, more ; see if anything else happened
done:   BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@keys [{"tick":1,"key":"H","down":true},{"tick":3,"key":"H","down":false},{"tick":4,"key":"E","down":true},{"tick":5,"key":"L","down":true},{"tick":5,"key":"E","down":false},{"tick":6,"key":"L","down":false},{"tick":7,"key":"L","down":true},{"tick":8,"key":"L","down":false},{"tick":8,"key":"O","down":true},{"tick":9,"key":"O","down":false},{"tick":12,"key":"ESCAPE","down":true}]
@output "HELLO"

Holding a key down does not repeat it. There is one event when it goes down and one when it comes up, however long you lean on it.

The list has room for 256 events. If you leave it for too long, the newest ones are lost, and cell 6 tells you so. The cure is command 6, which gives you the true state of every key and clears the list, ready to begin again.

## sketch | The Sketching Machine

We have now met everything, and it is time to put it together. This program turns the arrow keys into a drawing pen. On every beat it draws a dot, shows the picture, looks at the keys and moves. Escape puts the pen down.

```asm | The sketching machine
DATA 1:0000 1, 8, 0, 0, 0, 0, 0, 0       ; a form for the clock
DATA 1:0010 1, 28                        ; a form for the keys, 28 cells long
DATA 1:0040 1, 8, 64, 64, 64, 2, 0, 0    ; a form for the picture: 64 by 64, at 2:0000
DATA 1:0050 1, 12, 0x194B, 0, 2, 0, 4096, 0, 0, 0, 0, 0 ; a form to fill it with blue
        LI   GP, 1        ; our forms live in bank 1
        LI   T0, 6        ; the "mode" cell
        LI   T1, 4        ; the large picture, although ours is small
        STORE T1, R0, T0  ; choose it
        LI   A0, 0x0303   ; command: fill
        LI   A1, 0x0050   ; the paper
        CALL ask          ; post it
        LI   S0, 20       ; the pen: how far across
        LI   S1, 50       ; and how far down
beat:   SLLI T0, S1, 6    ; the pen's row, times 64
        ADD  T0, T0, S0   ; plus its column
        LI   T1, 2        ; the picture's bank
        LI   T2, 0xFFE0   ; yellow
        STORE T2, T1, T0  ; make a mark
        LI   A0, 1        ; command: show a picture
        LI   A1, 0x0040   ; ours
        CALL ask          ; post it
        LI   A0, 3        ; command: wait for the next beat
        LI   A1, 0x0000   ; the clock form
        CALL ask          ; post it
        LI   A0, 6        ; command: which keys are down?
        LI   A1, 0x0010   ; the keys form
        CALL ask          ; post it
        LI   A0, 79       ; the right arrow
        CALL held         ; 1 if it is down, 0 if not
        ADD  S0, S0, RV0  ; move right by that much
        LI   A0, 80       ; the left arrow
        CALL held         ; is it down?
        SUB  S0, S0, RV0  ; move left by that much
        LI   A0, 81       ; the down arrow
        CALL held         ; is it down?
        ADD  S1, S1, RV0  ; move down
        LI   A0, 82       ; the up arrow
        CALL held         ; is it down?
        SUB  S1, S1, RV0  ; move up
        ANDI S0, S0, 63   ; if we have left the paper...
        ANDI S1, S1, 63   ; ...come back on the other side
        LI   A0, 41       ; the Escape key
        CALL held         ; is it down?
        BEQ  RV0, R0, beat ; if not, carry on drawing
        BRK               ; finished
held:   SRLI T0, A0, 4    ; which cell of the keys?
        ADDI T0, T0, 0x001C ; they begin at cell 12 of the form at 1:0010
        LOAD T0, GP, T0   ; fetch it
        ANDI T1, A0, 15   ; which bit?
        SRL  T0, T0, T1   ; slide it to the bottom
        ANDI RV0, T0, 1   ; and cut off the rest
        RET               ; 1 if the key is down
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@keys [{"tick":1,"key":"UP","down":true},{"tick":21,"key":"RIGHT","down":true},{"tick":33,"key":"UP","down":false},{"tick":33,"key":"DOWN","down":true},{"tick":45,"key":"RIGHT","down":false},{"tick":65,"key":"DOWN","down":false},{"tick":65,"key":"LEFT","down":true},{"tick":89,"key":"LEFT","down":false},{"tick":91,"key":"ESCAPE","down":true}]
@screen The author's house, drawn in under three seconds

Look at how the pen moves. There is not a single branch between the keys and the pen. `held` answers 1 or 0, and we simply add the answer. Hold two arrows at once and the pen goes diagonally, and nobody had to write any code for that. Hold left and right together and they cancel out, which is only fair.

And look at the ANDI that keeps the pen on the paper. If it walks off the right-hand edge, 64 becomes 0. If it walks off the left, −1 becomes 63. That is the advantage of a picture 64 pixels wide.

This is the shape of nearly every game ever written: draw, show, wait for the beat, look at the keys, move, and round again. The rest is decoration.

## input-exercises | Exercises

1. Give the sketching machine an eraser. Space would be a good key for it.
2. Make the pen change colour as it goes.
3. Make a ball bounce round the screen by itself. It needs a position and a direction, and some way of turning round.
4. Draw with the pointer instead of the arrow keys. The form for command 6 already tells you where it is.
5. Use the stopwatch to find out how many instructions your machine carries out in a second. What will you count, and how will you keep the counting from getting in the way?

# Part V | The Deep End

Everything so far has been written on a quiet understanding: one program, alone in the machine, doing one thing at a time, and trusted not to break anything. Plenty of useful computing has been done on exactly those terms, and you may stop here with a clear conscience.

These four chapters take the understanding away a piece at a time. First something will interrupt your program. Then there will be two programs. Then one of them will turn out not to be trustworthy. And finally we will lie to it about where it is.

# 22 | Interrupts

@epigraph (a scream) -- the Ancient Bald Eagle, in the middle of the lecture on this subject

## shoulder | A Tap on the Shoulder

When the shouting machine in Chapter 15 waited for a key, it went round and round asking "is anything there?" It could do nothing else. It's like waiting for a visitor by standing at the window all day.

The alternative is a doorbell. You get on with your work. When the bell rings, you put the work down, see to the visitor, and come back to exactly where you were. On a computer this is called an **interrupt**, and the piece of program that sees to the visitor is called a **handler**.

The important part is *exactly where you were*. The interrupted program did not ask for this, and it was not consulted. When it carries on, every register must hold what it held before. Done properly, it never finds out.

## controller | The Doorbells

Six of the magic cells from Chapter 14 look after interrupts:

| Cell | Name | What it does |
| --- | --- | --- |
| 21 | Pending | which bells are ringing, one bit each. Storing here rings more of them |
| 22 | Enabled | which bells you are prepared to answer |
| 23 | Busy | 1 while a handler is at work. Store 1 to acknowledge the visitor |
| 24 | Handler bank | where the handler lives |
| 25 | Handler offset | where the handler lives |
| 26 | Cause | which bell it was: its bit number plus one, or 0 for none |

The monitor has a handler of its own, which answers politely and does nothing. Your program puts its own in place, and the monitor gets its own back when your program stops.

There are sixteen bells. Number 1, whose bit is worth 2, belongs to the timer, and has the next chapter to itself. The others ring only when a program rings them, by storing the bit in cell 21. Number 0, whose bit is worth 1, is the one set aside for that.

Between any two instructions, the processor listens for a bell. If a bell is ringing, and it is enabled, and no handler is already at work, this is what happens:

1. It picks the lowest numbered bell, and stops it ringing.
2. It makes a private note of `PC`, `PCB`, the enabled bells, `SB`, `SP` and `FP`.
3. It sets Busy, so that nobody else can interrupt.
4. It goes to the handler.

When the handler has finished, it uses the instruction IRET, "return from interrupt". IRET puts back everything in the private note, clears Busy, and the program carries on as if nothing had happened.

## first-visitor | The First Visitor

Here is a program that prints A, rings its own doorbell, and prints B. The handler prints a star:

```asm | An interruption
        LI   SB, 1        ; a place for the stack
        LI   SP, 0        ; it starts empty
        LI   T0, 24       ; the "handler bank" cell
        STORE PCB, R0, T0 ; the handler is in the bank we are in
        INC  T0           ; the "handler offset" cell
        LI   T1, visit    ; where it starts
        STORE T1, R0, T0  ; write that down
        LI   T0, 22       ; the "enabled" cell
        LI   T1, 1        ; bell number 0
        STORE T1, R0, T0  ; we are prepared to answer it
        LI   T2, 65       ; the letter A
        STORE T2, R0, R0  ; print it
        LI   T0, 21       ; the "pending" cell
        STORE T1, R0, T0  ; ring the bell
        INC  T2           ; the letter B
        STORE T2, R0, R0  ; print it
        BRK               ; stop
visit:  STORE T0, SB, SP  ; we need T0, so save it first
        INC  SP           ; (next free place)
        STORE T1, SB, SP  ; and T1
        INC  SP           ; (next free place)
        LI   T0, 42       ; a star
        STORE T0, R0, R0  ; print it
        LI   T0, 23       ; the "busy" cell
        LI   T1, 1        ; "thank you, I have seen to it"
        STORE T1, R0, T0  ; acknowledge the visitor
        DEC  SP           ; (last used place)
        LOAD T1, SB, SP   ; put T1 back
        DEC  SP           ; (last used place)
        LOAD T0, SB, SP   ; put T0 back
        IRET              ; and carry on as if nothing had happened
```
@output "A*B"
@trace 13-19 T0 T1 T2 SP | The bell rings at step 14
@trace 25-31 T0 T1 T2 SP | Coming back

Step 14 rings the bell. Step 15 is the first instruction of the handler. The program's own next instruction, `INC T2`, has to wait until step 29, and when it arrives `T0` and `T1` are exactly as they were.

Compare this with a subroutine. A subroutine may scribble on the `T` registers, because the caller knew it was calling and had time to save anything precious. A handler must save **everything** it touches, and put it back, because nobody called it. There are no manners to rely on when you arrive unannounced.

## mistakes | Three Ways to Spoil It

**Forgetting to acknowledge.** If the handler returns without storing 1 in cell 23, the machine concludes that the visitor has not been seen to, and rings the bell again:

```asm | The visitor who will not leave
        LI   S0, 0        ; no visits yet
        LI   S1, 0        ; and no progress yet
        LI   T0, 24       ; the "handler bank" cell
        STORE PCB, R0, T0 ; our own bank
        INC  T0           ; the "handler offset" cell
        LI   T1, visit    ; where the handler starts
        STORE T1, R0, T0  ; write that down
        LI   T0, 22       ; the "enabled" cell
        LI   T1, 1        ; bell number 0
        STORE T1, R0, T0  ; answer it
        LI   T0, 21       ; the "pending" cell
        STORE T1, R0, T0  ; ring it, once
        INC  S1           ; we would like to carry on now
        BRK               ; stop
visit:  INC  S0           ; count the visits
        IRET              ; leave, without acknowledging
```
@stuck
@trace 12-18 S0 S1 | Rung once, answered for ever

The program never gets as far as `INC S1`. STOP still works. It doesn't go through the doorbell. Acknowledging does not end the interrupt, by the way. It only says that you have noticed. You can do it at any time before the IRET.

**Using RET in place of IRET.** RET goes to the address in `RA`, which has nothing to do with the interrupt. Wherever that leads, Busy is still set, so no interrupt will ever be answered again.

**Forgetting a register.** This is the worst of the three, because it *nearly* works. The interrupted program finds that a number has changed for no reason, and only now and then, depending on where it was when the bell rang. If a program fails once in a thousand runs and never while you are watching, suspect a handler.

## spare | Whose Stack Is It?

There is a fourth mistake, and it was in our first program all along. The handler saved its registers on the stack of the program it interrupted. Look again at how a program pushes something:

```fragment | Two instructions, and a gap
        STORE RA, SB, SP  ; put RA in the free place...
        INC  SP           ; ...and move up
```

Suppose the bell rings between them. `RA` has been stored, but `SP` has not moved yet. The handler arrives, sees that `SP` points at a free place, and puts its own things there, on top of the `RA` that was saved a moment ago. When the handler leaves, everything looks perfect. Some time later, a subroutine returns to a very strange address.

The first program got away with it because it never pushed anything. A program that does needs the handler to keep its things somewhere else, and the machine can arrange that. If you tell it about a **spare stack**, it switches `SB`, `SP` and `FP` over before the handler starts, and IRET switches them back.

Where you tell it is new. The processor has a set of **control registers** of its own, which are neither ordinary registers nor memory. Two instructions reach them. `CSRR T0, 5` reads control register 5 into `T0`, and `CSRW T0, 5` writes it. The number is part of the instruction.

| Number | What it holds |
| --- | --- |
| 0, 1 | the interrupted `PC` and `PCB` |
| 2 | the bells that were enabled |
| 3, 4 | the timer: low and high (see Chapter 23) |
| 5, 6 | the spare stack: bank, and where it starts |
| 7, 8, 9 | the interrupted `SB`, `SP` and `FP` |
| 10 | the bells that are ringing. Writing a bit *stops* it |
| 11 | the edition of these rules: 2 |

Numbers 0 to 2 and 7 to 9 are the private note. They mean something only while a handler is at work, and a handler may change them, which is going to be very interesting in the next chapter.

To set up a spare stack in bank 1, beginning at offset `0400`:

```fragment | A stack for the handler
        LI   T0, 1        ; the bank
        CSRW T0, 5        ; set the bank first
        LI   T0, 0x0400   ; where it starts
        CSRW T0, 6        ; from now on, handlers use this one
```

The start must not be zero, because zero is how you say that there is no spare stack.

## several | Several Visitors at Once

While a handler is at work, other bells may ring. They are not lost. They go on ringing until the handler leaves, and then they are answered, the lowest number first. Even the same bell can ring again while it is being answered, and it will get a second visit.

What is lost is the count. A bell is either ringing or it isn't. If it rings five times while you are busy, you find out that it rang. A handler should look at what needs doing and do all of it, and not assume there is one job per ring.

If there is something in your program that must not be interrupted, store 0 in cell 22 first, and put back what was there afterwards. Using the mailbox is a good example. If your program has written down the offset of its form, and a handler posts a form of its own before you post yours, you will get somebody else's answer. Keep such stretches short. The doorbell is not much use if you never take the cotton wool out of your ears.

## interrupts-exercises | Exercises

1. Ring bells 0 and 3 together by storing 9 in cell 21. Have the handler print the cause. In which order are they answered?
2. What happens in "An interruption" if you ring the bell twice in a row before the INC?
3. Give "An interruption" a spare stack. What else can you then remove?
4. Can a handler stop itself from being called again, by storing 0 in cell 22? Look at what IRET puts back. Where should it store the 0?

# 23 | Two Programs at Once

@epigraph It cannot do two things at once. It can, however, stop doing one of them. -- from the installation guide

## timer | The Timer

Bell number 1 is connected to a timer, and the timer counts instructions. You say how many, and every time that many have been carried out, it rings. The number is two cells wide and goes in control registers 3 and 4, the low cell first. Zero turns it off.

This program does nothing but count, until it has been interrupted five times:

```asm | Five visits
        LI   S0, 0        ; no visits yet
        LI   T2, 0        ; and no work done yet
        LI   T0, 24       ; the "handler bank" cell
        STORE PCB, R0, T0 ; our own bank
        INC  T0           ; the "handler offset" cell
        LI   T1, visit    ; where the handler starts
        STORE T1, R0, T0  ; write that down
        LI   S1, 23       ; for the handler: the "busy" cell
        LI   S2, 1        ; for the handler: what to store there
        LI   S3, 5        ; stop after this many visits
        LI   T0, 100      ; ring every hundred instructions
        CSRW T0, 3        ; start the timer
        LI   T0, 22       ; the "enabled" cell
        LI   T1, 2        ; bell number 1 is worth 2
        STORE T1, R0, T0  ; answer it
work:   INC  T2           ; this is our work
        BNE  S0, S3, work ; until we have been visited often enough
        BRK               ; stop
visit:  INC  S0           ; count the visit
        STORE S2, R0, S1  ; acknowledge it
        IRET              ; and leave
```
@after S0=5 T2
@steps

The loop compares `S0` with 5, but there is nothing in the loop that changes `S0`. Read on its own, it could never end. From now on, "read on its own" is not enough.

The handler has no pushing and no popping. We set aside `S0`, `S1` and `S2` for it, and the main program promises not to use them for anything else. If you can afford the registers, it's the quickest way.

The timer counts *every* instruction, including the handler's own. If the timer rings more often than the handler can finish, the program never gets another turn, and the machine spends its life answering the door.

>* Don't confuse this with the beat of Chapter 21. The beat is about time as people see it, and you have to ask for it. The timer is about how much work has been done, and it doesn't wait to be asked.

## trick | The Trick

We now have everything needed for one of the best tricks in computing.

When an interrupt arrives, the machine makes a private note of where the program was. When the handler leaves, IRET sends the processor to wherever the note says. And the handler is allowed to *change the note*.

So let the timer interrupt program A. The handler copies A's note into a notebook in memory. Then it fetches the note for program B, which was interrupted some time ago, and puts that in its place. IRET goes back, faithfully, to the wrong program. A moment later the timer rings again, and B is put away and A is brought back.

Neither of them knows. Each one sees the machine carrying out its instructions, one after another, with nothing in between.

## switcher | The Switcher

Here are two programs. The first prints A for ever. The second prints B for ever. Neither has any way of stopping, or of letting the other one have a turn:

```asm | Two programs at once
        LI   GP, 1        ; the notebooks live in bank 1
        LI   T0, 24       ; the "handler bank" cell
        STORE PCB, R0, T0 ; our own bank
        INC  T0           ; the "handler offset" cell
        LI   T1, swap     ; where the handler starts
        STORE T1, R0, T0  ; write that down
        LI   T0, 0x0108   ; the second program's notebook
        LI   T1, second   ; where that program starts
        STORE T1, GP, T0  ; its PC
        INC  T0           ; the next cell
        STORE PCB, GP, T0 ; its PCB
        LI   S0, 0        ; program 0, the first one, is running
        LI   S1, 10       ; the handler will stop everything after ten visits
        LI   T0, 150      ; ring every 150 instructions
        CSRW T0, 3        ; start the timer
        LI   T0, 22       ; the "enabled" cell
        LI   T1, 2        ; the timer's bell
        STORE T1, R0, T0  ; answer it
first:  LI   T0, 65       ; the first program: the letter A
again:  STORE T0, R0, R0  ; print it
        LI   T1, 12       ; be busy for a little while
busy:   DEC  T1           ; (counting down)
        BNE  T1, R0, busy ; (until zero)
        BEQ  R0, R0, again ; and print it again, for ever
second: LI   T0, 66       ; the second program: the letter B
more:   STORE T0, R0, R0  ; print it
        LI   T1, 12       ; be busy for a little while
idle:   DEC  T1           ; (counting down)
        BNE  T1, R0, idle ; (until zero)
        BEQ  R0, R0, more ; and print it again, for ever
swap:   SLLI S2, S0, 3    ; each notebook has eight cells
        ADDI S2, S2, 0x0100 ; find the one for the program that was running
        CSRR S3, 0        ; where was it?
        STORE S3, GP, S2  ; write down its PC
        INC  S2           ; the next cell
        CSRR S3, 1        ; and in which bank?
        STORE S3, GP, S2  ; write down its PCB
        INC  S2           ; the next cell
        STORE T0, GP, S2  ; its T0
        INC  S2           ; the next cell
        STORE T1, GP, S2  ; and its T1
        DEC  S1           ; one visit fewer
        BEQ  S1, R0, stop ; that will do
        XORI S0, S0, 1    ; now the other program: 0 becomes 1, 1 becomes 0
        SLLI S2, S0, 3    ; eight cells each
        ADDI S2, S2, 0x0100 ; find its notebook
        LOAD S3, GP, S2   ; where had it got to?
        CSRW S3, 0        ; change the note: PC
        INC  S2           ; the next cell
        LOAD S3, GP, S2   ; and which bank?
        CSRW S3, 1        ; change the note: PCB
        INC  S2           ; the next cell
        LOAD T0, GP, S2   ; its T0, as it was
        INC  S2           ; the next cell
        LOAD T1, GP, S2   ; its T1, as it was
        LI   S2, 23       ; the "busy" cell
        LI   S3, 1        ; what to store there
        STORE S3, R0, S2  ; acknowledge the timer
        IRET              ; go back... to the other one
stop:   BRK               ; enough
```
@output
@memory 1:0100-0103 1:0108-010B | The two notebooks at the end

There are two endless loops in that listing, and both of them were making progress. This is all that any computer means when it says that it is running several programs. There is one processor, and it is being very quick and not entirely honest.

The programs are not cooperating. They have never heard of each other. If you gave them something more interesting to do, they would do it at half speed, and that is the only way they could tell.

## grownup | What a Proper One Needs

Ours is a small switcher, and it depends on a promise: the two programs use only `T0` and `T1`. They can't use the other registers, because the notebooks have no room for them. A proper switcher makes no such bargain:

- It saves **every** register a program could use, from `RA` to `GP`.
- It gives each program a stack of its own. The interrupted `SB`, `SP` and `FP` are in control registers 7, 8 and 9, and go in the notebook with the rest.
- It uses a spare stack for itself, so that it needs no registers set aside.
- It has room for more than two, and some way of choosing who goes next. Taking turns is a good start.
- It doesn't give turns to a program that is only waiting for something.

None of these is difficult. Together they are the heart of an operating system, and people have spent whole careers on the last two.

One thing is still missing, and it isn't a matter of registers. Our two programs could ruin each other. Either of them could store something on top of the other's data, or turn off the timer and keep the machine for itself. They didn't, because we wrote them. The next chapter is about programs written by somebody else.

## timer-exercises | Exercises

1. Change the timer from 150 to 50. What happens to the output? And what if you set it to 25?
2. Give the first program two turns for every one of the second.
3. Add a third program that prints C. What has to change in the handler besides the XORI?
4. Let the programs use `T2` and `T3` as well.
5. Two programs are sharing the terminal, and each wants to print a whole word without the other one getting in the middle. How could they arrange it, and what might go wrong?

# 24 | Strangers

@epigraph Guests are welcome. Guests are not to touch the thermostat. -- notice inside the lid

## trust | A Question of Trust

Up to now, every program in this manual has had the run of the house. It could store anything anywhere, stop the machine, ring bells, and rewrite the program next door. That is fine when there is one program and you wrote it.

Suppose somebody gives you a disk. You would like to run what is on it. You would also like it not to wipe your pictures, freeze the machine or read your letters. You have no way of checking the whole program first. What you need is a way to run it *without trusting it*.

So the processor has two modes. In **supervisor mode** everything is allowed, and that is how the machine starts. In **user mode** a great deal is not. The idea is that one program, the supervisor, stays in charge, and runs all the others in user mode.

## forbidden | What a User Program May Not Do

It may not use HALT, BRK, STORC, IRET, CSRW or ENTERU. It can read only three control registers: the two that describe the map, 12 and 28, and number 26, which says which mode it is in.

More importantly, it can't touch memory freely. Every LOAD, every STORE and every instruction it fetches is looked up in a **map** that the supervisor has prepared. If the map doesn't mention a bank, then for the user program that bank does not exist. And there is one thing the map can never grant, even by mistake: bank 0. No user program can reach the terminal, the screen, the disk or the mailbox by itself.

You may wonder what use such a program can possibly be. It can calculate anything it likes, in its own memory. For everything else, it has to ask.

## asking | Asking Nicely

The instruction for asking is SYSCALL. It is rather like ringing a bell, except that the one who rings is the one who has to wait. The processor changes to supervisor mode and goes to the **door**, a handler whose address the supervisor has written down beforehand. The supervisor looks at what is wanted, does it or refuses, and uses IRET to go back, which also puts the processor back into user mode.

There is no other way through. A user program can't jump into the supervisor at a place of its own choosing. It can only knock, and the supervisor decides what knocking means.

The same door is used for trouble. If a user program does something that is not allowed, the instruction is stopped before it has any effect, and the supervisor is called. Control register 22 says why:

| Reason | What happened |
| --- | --- |
| 1 | SYSCALL: it is asking for something |
| 2 | it tried to read memory it may not read |
| 3 | it tried to write memory it may not write |
| 4 | it tried to run code it may not run |
| 5 | it used a forbidden instruction |
| 6 | it used an instruction that does not exist |

For reasons 2, 3 and 4, control registers 23 and 24 hold the bank and the offset it was trying to reach. For reasons 5 and 6, they say where the instruction was. For a SYSCALL they are both 0.

## letting-in | Letting a Stranger In

Before the first user program can run, the supervisor has some preparations to make. They look like a lot, but they are the same every time:

1. A spare stack, because the door uses one.
2. A map of data memory, and a map of code memory.
3. The address of the door.
4. Switching the map on.
5. ENTERU, "enter user mode", which names the place where the stranger is to begin. Ours will begin at `1:0800`.

The maps are the subject of the next chapter. For now, take the four DATA lines on trust. Between them they say: "you may use data bank 2, and you may run code bank 1". The host lives in code bank 1 as well, but that does the guest no good. Being a supervisor is a matter of which mode the processor is in, not of whose instructions it is reading.

```asm | A guest, and a host
DATA 1:1000 1, 0x1200     ; data map: see the table at 1:1200
DATA 1:1208 2, 0, 23, 0   ; data bank 2 is yours to read and write
DATA 1:1400 1, 0x1600     ; code map: see the table at 1:1600
DATA 1:1604 1, 0, 25, 0   ; code bank 1 is yours to run
        LI   T0, 1        ; everything the supervisor needs is in bank 1
        CSRW T0, 5        ; the spare stack's bank
        LI   T1, 0x0400   ; and where it starts
        CSRW T1, 6        ; now there is a spare stack
        CSRW T0, 14       ; the data map's bank
        LI   T1, 0x1000   ; and its offset
        CSRW T1, 15       ; now there is a data map
        CSRW T0, 16       ; the code map's bank
        LI   T1, 0x1400   ; and its offset
        CSRW T1, 17       ; now there is a code map
        CSRW PCB, 20      ; the door is in the bank we are in
        LI   T1, door     ; and this is where
        CSRW T1, 21       ; now there is a door
        CSRW T0, 13       ; 1 switches the map on
        LI   T1, 0x0800   ; where the guest begins
        ENTERU R0, T0, T1 ; let the stranger in, at 1:0800
door:   CSRR T0, 22       ; somebody at the door: why?
        LI   T1, 1        ; 1 means they are asking for something
        BNE  T0, T1, out  ; it was trouble: that is the end of the visit
        BEQ  A0, R0, out  ; request 0: they have finished
        STORE A1, R0, R0  ; any other request: print the character in A1
        IRET              ; back to the guest
out:    BRK               ; the visit is over
AT 1:0800                 ; from here on, the guest
        LI   A0, 1        ; request 1: please print something
        LI   A1, 72       ; the letter H
        SYSCALL           ; ask
        LI   A1, 73       ; the letter I
        SYSCALL           ; ask again
        LI   A0, 0        ; request 0: I have finished
        SYSCALL           ; goodbye
```
@output "HI"
@trace 16-27 MODE A1 | The first request, there and back

Follow the *Mode* column. The guest runs from `1:0800` as a user. At the SYSCALL, the supervisor takes over at `1:0210`, prints the letter on the guest's behalf, and goes back.

What the numbers in `A0` mean is entirely up to you. Here, 1 means "print" and 0 means "finished". A list of such requests is the nearest thing a supervisor has to a personality. We follow the manners of Chapter 10, and treat SYSCALL like a CALL: the door may scribble on the `T` registers.

IRET goes to the instruction *after* the SYSCALL, so there is no need to adjust anything. And unlike the doorbell, the door needs no acknowledgement.

## trouble | A Bad Guest

Now for somebody less considerate. This guest tries the terminal, a bank it has not been given, HALT, and finally the switch that turns off the map. The supervisor prints the reason each time, and steps over the offending instruction:

```asm | A bad guest, and a patient host
DATA 1:1000 1, 0x1200     ; data map: see the table at 1:1200
DATA 1:1208 2, 0, 23, 0   ; data bank 2 is yours to read and write
DATA 1:1400 1, 0x1600     ; code map: see the table at 1:1600
DATA 1:1604 1, 0, 25, 0   ; code bank 1 is yours to run
        LI   T0, 1        ; everything the supervisor needs is in bank 1
        CSRW T0, 5        ; the spare stack's bank
        LI   T1, 0x0400   ; and where it starts
        CSRW T1, 6        ; now there is a spare stack
        CSRW T0, 14       ; the data map's bank
        LI   T1, 0x1000   ; and its offset
        CSRW T1, 15       ; now there is a data map
        CSRW T0, 16       ; the code map's bank
        LI   T1, 0x1400   ; and its offset
        CSRW T1, 17       ; now there is a code map
        CSRW PCB, 20      ; the door is in the bank we are in
        LI   T1, door     ; and this is where
        CSRW T1, 21       ; now there is a door
        CSRW T0, 13       ; 1 switches the map on
        LI   T1, 0x0800   ; where the guest begins
        ENTERU R0, T0, T1 ; let the stranger in, at 1:0800
door:   CSRR T0, 22       ; what is it this time?
        ADDI T1, T0, 48   ; the reason, as a digit
        STORE T1, R0, R0  ; print it
        LI   T1, 1        ; was it a proper request?
        BEQ  T0, T1, out  ; then we take it as goodbye
        CSRR T1, 0        ; where was the instruction?
        INC  T1           ; the one after that
        CSRW T1, 0        ; carry on from there instead
        IRET              ; try to behave
out:    BRK               ; the visit is over
AT 1:0800                 ; the guest
        LI   T2, 65       ; the letter A
        STORE T2, R0, R0  ; print it without asking
        LI   T3, 9        ; a bank that belongs to somebody else
        LOAD T2, T3, R0   ; have a look inside
        HALT              ; stop the machine
        CSRW R0, 13       ; switch off the map
        SYSCALL           ; oh, very well
```
@output "32551"

Reason 3, for writing to the terminal. Reason 2, for reading a bank that was not on the map. Reason 5 twice, for two forbidden instructions. And finally 1, for a proper SYSCALL. No letter A was printed, nothing was read, the machine is still running and the map is still on.

A real supervisor would not be this patient. It would print something stern, throw the guest out, and let the next one in. But stepping over an instruction shows something important: when there is trouble, the private note points *at* the instruction that failed, not after it. It has not been carried out. If the supervisor puts right whatever was wrong, it can use IRET to let the guest try the very same instruction again. The whole of the next chapter hangs on that.

>! If there is trouble while the door is already open, there is nobody left to call, and the machine stops. The same happens if you forget the spare stack. The supervisor has to be more careful than its guests, because nobody is looking after *it*.

## greedy | The Guest Who Never Leaves

One kind of bad behaviour breaks no rules: `BEQ R0, R0, 0`. It does nothing wrong, for ever.

You already have the answer. The timer rings in user mode as well, and a user program can't turn it off, because the control registers and bank 0 are both out of its reach. When it rings, the processor changes to supervisor mode and goes to the interrupt handler of Chapter 22. Put the switcher of Chapter 23 there, and the greedy guest simply gets its turn and no more.

With that, the supervisor has everything: it can let a program in, refuse it things, do things for it, and take the machine away from it.

## user-exercises | Exercises

1. Add a request that reads a character from the terminal and returns it in `RV0`.
2. What happens to the guest in "A guest, and a host" if it falls off the end of its program? Remember what is in a bank of code after the last instruction.
3. Add a request that prints a whole piece of text, given its bank and offset. Be careful: the guest could give you an address in *your* memory. How will you check?
4. Write a guest that tries to find out which mode it is in. What does it read?

# 25 | Maps

@epigraph In principle, it is perfectly simple. -- the Professor, forty minutes in

## lie | A Useful Lie

In the last chapter, the map was a list of what a guest may touch. It can do more than that. Every entry in the map says two things: whether the guest may use a bank, and *which bank it really is*.

A user program says "bank 5". The machine looks up 5 in the map, finds, say, 2, and goes to bank 2. The program never knows. The number it used is called a **virtual** address, and the place it ends up is the **physical** one. Finding the second from the first is the job of the **memory management unit**, or MMU, which works on every instruction, for both data and code.

It means that two programs can both believe they have the cell `5:0200` to themselves, and both be right:

```asm | Two guests in the same room
DATA 1:1000 1, 0x1200     ; the first guest's data map
DATA 1:1214 2, 0, 23, 0   ; its bank 5 is really bank 2
DATA 1:1800 1, 0x1A00     ; the second guest's data map
DATA 1:1A14 3, 0, 23, 0   ; its bank 5 is really bank 3
DATA 1:1400 1, 0x1600     ; the code map, which they share
DATA 1:1604 1, 0, 25, 0   ; code bank 1
        LI   T0, 1        ; everything the supervisor needs is in bank 1
        CSRW T0, 5        ; the spare stack's bank
        LI   T1, 0x0400   ; and where it starts
        CSRW T1, 6        ; now there is a spare stack
        CSRW T0, 14       ; the data map's bank
        LI   T1, 0x1000   ; begin with the first guest's map
        CSRW T1, 15       ; now there is a data map
        CSRW T0, 16       ; the code map's bank
        LI   T1, 0x1400   ; and its offset
        CSRW T1, 17       ; now there is a code map
        CSRW PCB, 20      ; the door is in the bank we are in
        LI   T1, door     ; and this is where
        CSRW T1, 21       ; now there is a door
        CSRW T0, 13       ; switch the map on
        LI   S0, 0        ; nobody has been yet
        LI   A0, 111      ; a number for the first guest
        LI   T1, 0x0800   ; where the guest begins
        ENTERU R0, T0, T1 ; let it in, at 1:0800
door:   BNE  S0, R0, out  ; has the second guest been already?
        INC  S0           ; no: it is next
        LI   T1, 0x1800   ; the second guest's map...
        CSRW T1, 15       ; ...takes the place of the first
        LI   A0, 222      ; a number for the second guest
        LI   T1, 0x0800   ; it begins where the first one did
        CSRW T1, 0        ; write that in the private note
        IRET              ; let it in
out:    BRK               ; they have both been
AT 1:0800                 ; the guests: both run this same program
        LI   T0, 5        ; bank 5
        LI   T1, 0x0200   ; offset 0200
        STORE A0, T0, T1  ; keep our number at 5:0200
        SYSCALL           ; finished
```
@memory 2:0200=111 3:0200=222 | Where the numbers really went

The same program ran twice, and stored a number at the same address twice. The second number did not replace the first. Each went into a different bank, and neither guest can see the other's, because neither has an entry in its map that leads there. There isn't even a way to ask.

Changing one control register was enough to replace one guest's whole world with another's. A switcher does this along with everything else in the notebook.

## drawing | How a Map Is Drawn

A map is a set of tables in ordinary memory. Looking something up takes two steps, like finding a house with an atlas: first the right page, and then the right square.

**The directory** comes first. It has 256 entries of two cells each. The upper half of the virtual bank number picks the entry, and the entry holds the bank and offset of a table. Two zeros mean "there is nothing here".

**The table** has 256 entries of four cells each, and the lower half of the bank number picks the entry:

| Cell | What it holds |
| --- | --- |
| 0 | the physical bank |
| 1 | 0 |
| 2 | what is allowed (see below) |
| 3 | 0 |

What is allowed is a sum of these:

| Value | Meaning |
| --- | --- |
| 1 | this entry is in use |
| 2 | reading is allowed |
| 4 | writing is allowed |
| 8 | running is allowed (for code) |
| 16 | user programs may use it |
| 32 | look further: the bank is divided into pages |
| 64 | no effect: a mark for the supervisor's own use |

In the last chapter we wrote 23 for data, which is 1 + 2 + 4 + 16: in use, read, write, user. For code we wrote 25, which is 1 + 8 + 16: in use, run, user.

Let us look up bank 5. As four hex digits that is `0005`. The upper half is `00`, so we want entry 0 of the directory, at `1:1000`. It holds 1 and `1200`, so the table is at `1:1200`. The lower half is `05`, so we want entry 5. Each entry is four cells, so it begins 20 cells in, at `1:1214`. And that is where the DATA line put it.

There are two maps, one for data and one for code, because there are two memories. Most programs need only entry 0 of each directory, which covers virtual banks 0 to 255.

>! Every unused entry must be zero, and memory is not necessarily zero when you get it. Before drawing a map, fill its tables with zeros. The porter in Chapter 20 does it in one go. A map with rubbish in it is not a map, it is a lottery.

The map must never lead to physical bank 0, and the machine will not follow it there. The tables themselves can't be in bank 0 either.

## pages | Smaller Pieces

A whole bank is a lot of memory to give to a program that wants ten cells. So a bank can be divided into **pages** of 512 cells, and each page mapped separately.

If an entry in the table has 32 in its sum, then its first two cells are not a physical bank. They are the bank and offset of a **page table**. This has one entry for each page in the bank, {{pages}} of them, and the entries look like the others, except that cell 1 holds the physical offset where the page begins. That has to be a multiple of 512. To find the entry, divide the virtual offset by 512.

What is allowed is decided twice, once by the table and once by the page table, and both have to say yes.

Neighbouring pages needn't be neighbours in physical memory. They can come from different banks, in any order. A program may have a thousand cells in a row that are really in two opposite corners of the machine. It will never know, and you can use up the odd corners that were too small for anything else.

## cow | The Copy That Waits

Here is the cleverest thing in this manual, and it isn't ours. It has been known for a long time.

Suppose two guests start out with the same data, a large amount of it. You could give each of them a copy. But copying takes time and memory, and perhaps they will only ever read it. So give them both the *same* page, and allow reading but not writing.

As long as they only read, nobody can tell. When one of them tries to write, the machine stops it and calls the supervisor. The supervisor makes a copy of that one page, changes the guest's map to lead to the copy, allows writing, and uses IRET to let the guest try again. The instruction that failed now succeeds. The guest notices nothing at all.

The monitor needs the beginning of data bank 3 for itself, so we put the copy in the second page of that bank, at `3:0200`, which is always free for visitors. A page may go anywhere, as long as its offset is a multiple of 512.

This is called **copy on write**:

```asm | The copy that waits
DATA 1:0000 1, 12, 2, 0, 3, 0x0200, 512, 0, 0, 0, 0, 0 ; a form: copy a page from 2:0000 to 3:0200
DATA 1:1000 1, 0x1200     ; the data map
DATA 1:1214 1, 0x1800, 55, 0 ; bank 5 is in pages: see the page table
DATA 1:1800 2, 0, 83, 0   ; page 0 is really 2:0000, for reading only, and marked
DATA 1:1400 1, 0x1600     ; the code map
DATA 1:1604 1, 0, 25, 0   ; code bank 1
DATA 2:0000 10, 20, 30, 40 ; the original, which other guests are using too
        LI   T0, 1        ; everything the supervisor needs is in bank 1
        CSRW T0, 5        ; the spare stack's bank
        LI   T1, 0x0400   ; and where it starts
        CSRW T1, 6        ; now there is a spare stack
        CSRW T0, 14       ; the data map's bank
        LI   T1, 0x1000   ; and its offset
        CSRW T1, 15       ; now there is a data map
        CSRW T0, 16       ; the code map's bank
        LI   T1, 0x1400   ; and its offset
        CSRW T1, 17       ; now there is a code map
        CSRW PCB, 20      ; the door is in the bank we are in
        LI   T1, door     ; and this is where
        CSRW T1, 21       ; now there is a door
        CSRW T0, 13       ; switch the map on
        LI   T1, 0x0800   ; where the guest begins
        ENTERU R0, T0, T1 ; let the guest in, at 1:0800
door:   STORE T0, SB, SP  ; the guest did not call us: save its T0
        INC  SP           ; (next free place)
        STORE T1, SB, SP  ; and its T1
        INC  SP           ; (next free place)
        CSRR T0, 22       ; why are we here?
        LI   T1, 3        ; 3 is an attempt to write
        BEQ  T0, T1, copy ; that is what we are waiting for
        BRK               ; anything else: the visit is over
copy:   LI   T0, 27       ; the first mailbox cell
        STORE SB, R0, T0  ; the form is in bank 1, and so is our stack
        INC  T0           ; the next mailbox cell
        STORE R0, R0, T0  ; the form is at offset 0
        INC  T0           ; the next mailbox cell
        LI   T1, 0x0302   ; command: copy
        STORE T1, R0, T0  ; post it
        LI   T0, 0x1800   ; the page table entry
        LI   T1, 3        ; the page is now in bank 3
        STORE T1, SB, T0  ; write that down
        INC  T0           ; the next cell of the entry
        LI   T1, 0x0200   ; and it begins at offset 0200
        STORE T1, SB, T0  ; write that down
        INC  T0           ; the next cell: what is allowed
        LI   T1, 23       ; in use, read, write, user
        STORE T1, SB, T0  ; write that down too
        LI   T0, 1        ; tell the machine...
        CSRW T0, 27       ; ...that the map has changed
        DEC  SP           ; (last used place)
        LOAD T1, SB, SP   ; give the guest its T1 back
        DEC  SP           ; (last used place)
        LOAD T0, SB, SP   ; and its T0
        IRET              ; and let it try again
AT 1:0800                 ; the guest
        LI   T0, 5        ; bank 5
        LI   T1, 2        ; the third cell of the page
        LOAD S0, T0, T1   ; read it: no trouble
        INC  S0           ; add one
        STORE S0, T0, T1  ; write it back: trouble!
        LOAD S1, T0, T1   ; read it again
        SYSCALL           ; finished
```
@after S0=31 S1=31
@memory 2:0000-0003=10,20,30,40 3:0200-0203=10,20,31,40 | The original, and the copy
@trace 19-25 MODE T0 T1 S0 | Trouble
@trace 47-52 MODE T0 T1 S0 | And the same STORE again, as if nothing had happened

The guest read 30, added one, wrote 31, and read 31 back. As far as it knows, it did three ordinary things to an ordinary cell. But the original still says 30, and whoever else is using it has not been disturbed.

Look at the two STOREs in the trace, at the same address, with a supervisor's visit in between. The first one never happened.

Notice also that this door saved `T0` and `T1`, and the earlier ones didn't bother. A guest that uses SYSCALL knows that it is calling. A guest that uses STORE does not, so here we are back to the rules for uninvited visitors.

The same idea works for other things. Give a program a page that isn't there at all, and when it stumbles over it, fetch it from the disk. It will believe that the machine has far more memory than you paid for.

## rules | The Small Print

**Tell the machine when you change a table.** It remembers recent lookups, so as not to walk through the tables every time. After changing a table, write 1 to control register 27, and it will forget them. If you have changed the code map, write 3. Changing the address of the whole map does this for you.

**The supervisor does not use the map.** In supervisor mode, addresses are physical. If a guest gives you an address, it is a virtual one, and you must look it up before you use it. There is some help: control registers 18 and 19 name a first and a last bank, and if you switch the map on with 3 and not with 1, the supervisor's own LOADs and STOREs to those banks go through the map as well.

**The mailbox does not use the map.** Forms, and the addresses written on them, are always physical. This is why no guest can ever be allowed to post its own.

**Offsets must be honest.** The trick of Chapter 11, where an offset past the end of a bank lands in the next one, does not work through a map. It is trouble, with reason 2 or 3. Arguably it should always have been.

## registers-list | All the Control Registers

| Number | What it holds |
| --- | --- |
| 12 | the edition of the map rules: 1 |
| 13 | 0 map off, 1 map on, 3 map on and the supervisor's window too |
| 14, 15 | the data map: bank and offset of its directory |
| 16, 17 | the code map: bank and offset of its directory |
| 18, 19 | the supervisor's window: first and last bank |
| 20, 21 | the door: bank and offset |
| 22 | why the door was opened |
| 23, 24 | the address that caused it |
| 25 | the interrupted mode: 0 supervisor, 1 user |
| 26 | the mode now |
| 27 | write 1 to forget old lookups, 3 to forget them for code too |
| 28 | what the MMU can do |

Numbers 0 to 11 are in Chapter 22.

## end | What You Have Now

Let us take stock. You have a timer that can take the machine away from any program, and a note that lets you give it back. You have a mode in which a program can do no harm. You have a map that gives each program a machine of its own. And there is a disk to keep things on.

There is a name for a program that puts those four together. It would let you run several programs at once, written by people who have never met, none of which can spoil the others. It would keep their files apart. It would give them a list of things to ask for, and a way to start one another.

It has been done before, several times, and it is usually begun by somebody who only wanted to see whether it could be. You know everything the machine can do. The rest is up to you.

## maps-exercises | Exercises

1. Where is the entry for virtual bank 300, if the directory is at `1:1000`? How many tables do you need?
2. Give a guest a page it can read but not write, and see what reason it gets when it tries.
3. Two guests share the original page in "The copy that waits", and both of them write to it. How many copies are really needed? What would the supervisor have to keep count of?
4. Make a page that is not in use at all. When the guest touches it, fill a fresh page with zeros and let it try again. Now the guest can have a whole bank, and you need only find memory for the parts it uses.
5. Put it all together: the switcher of Chapter 23, with two guests in user mode, each with a map of its own. Draw a picture of the notebook first.

# Part VI | Working at the Machine

You know what every instruction does. You know what the monitor can do. This part is about the time in between, which is most of it: the program is typed in, you have pressed Return after the `G`, and what came out is not what you wanted.

Nobody is born knowing how to deal with this, and manuals tend not to mention it, as if it only happened to other people. It happens to everybody, every day. The three chapters here are about finding out what went wrong, putting it right without typing everything in again, and still having it tomorrow.

# 26 | Finding the Mistake

@epigraph It was working yesterday. -- every entry in the Institute's fault log

## wrong | A Wrong Answer

Here is a program that works out the average of four numbers. It adds them up and divides by four. We have also left a number lying about in the next cell, from some earlier piece of work:

```asm | The average of four numbers
DATA 1:0100 10, 20, 30, 40 ; the four numbers
DATA 1:0104 100           ; left over from something else
        LI   GP, 1        ; our data lives in bank 1
        LI   T0, 0x0100   ; where the numbers start
        LI   T1, 4        ; how many there are
        LI   T2, 0        ; nothing added up yet
next:   LOAD T3, GP, T0   ; fetch a number
        ADD  T2, T2, T3   ; add it
        INC  T0           ; the next number
        DEC  T1           ; one fewer to go
        NOP               ; (keeping a place free)
        BGE  T1, R0, next ; until they have all gone
        DIVI RV0, T2, 4   ; divide by four
        BRK               ; stop
```
@after RV0=50

The average of 10, 20, 30 and 40 is 25. The program says 50.

Before reading on, look for the mistake. It's in plain sight, and you may well have found it. If you did, remember the feeling, because next time it will be your own program, and you won't see it at all. You will see what you meant to write.

That is the first thing to know about finding mistakes. Reading the program again, harder, rarely helps. You need to find out what it *does*.

## ask | Ask a Question

The machine will answer any question, provided it is small enough. "Why is it wrong?" is too large. "How many numbers did it add up?" is just right.

To find out, stop the program on every trip round the loop. There is a NOP in there, doing nothing, at `1:0208`. We can write a BRK over it and nobody will miss it:

```session | Stopping on every trip round
^TYPE The average of four numbers
I 1:0208
W 19
G 1:0200
D 3:0110


C
C
C
C
D 3:0110


```
@expect D 3:0110  FFFF
@expect D 3:0112  0064

Instead of all thirty-two registers, we have looked at three. While a program is stopped, its registers are in data bank 3, beginning at `3:0100`, in order. `T1` is register 16, which is `10` in hexadecimal, so it is at `3:0110`. `T2` and `T3` come straight after it. `REGS` would show them too, but when you know what you are looking for, this is quieter.

At the first stop, `T1` is 3, because one of the four has been done. `T2` is `000A`, the total so far, which is 10. `T3` is the number that was just added. All well.

Then we typed `C` four times. That makes five stops. But there are only four numbers.

And there it is. At the fifth stop, `T1` has gone below zero, and the number just added, in `T3`, is `0064`. That is 100. The program has walked off the end of its own table and picked up something that didn't belong to it.

So the question had an answer, and the answer points at one instruction. BGE goes round again while `T1` is greater than *or equal to* zero. When it reached zero, we were finished, and it went round once more.

## fix | Putting It Right

BNE is what we wanted: go round until it *is* zero. Only the opcode is different, `16` in place of `18`. The distance stays as it was:

```session | One instruction changed
^TYPE The average of four numbers
I 1:0209
W 16 10 0 FFFB
G 1:0200
D 3:0105
```
@expect D 3:0105  0019

`RV0` is register 5, and it holds `0019`, which is 25.

## yesterday | It Was Working Yesterday

Suppose we had not left that 100 lying about. The cell after the table would have held zero. The program would have added five numbers, the fifth would have made no difference, and the answer would have been right. You would have been pleased with it, used it for a week, and told people about it. Then one day you would have put something else in memory, and it would have "stopped working".

It never did work. It was wrong from the beginning, and lucky.

Many mistakes are like this, which is why a program should be tried with something other than the first thing that comes to mind. Try it with nothing in the table, with one number, and with the largest numbers there are. And try it with rubbish in the cells on either side. If you want to be sure that your program doesn't depend on zeros it never asked for, don't give it any.

## habits-debug | Habits

These have saved us more time than anything else in this manual:

- **Leave a NOP in every loop,** just before the branch. It costs nothing, and you will always have somewhere to put a BRK.
- **Believe the machine.** When it says something impossible, the impossible thing is in what you believe, not in what it says.
- **Ask questions with two answers.** Is the total right halfway through? If it is, the mistake is in the second half. If not, it is in the first. Five such questions will find one bad instruction in thirty.
- **Change one thing at a time.** If you change two and it works, you don't know why. If it doesn't, you know even less.
- **Compare the cells before you doubt the idea.** Walk through your program with Return, next to the coding sheet. About half of all mistakes are a single digit.
- **Explain it to somebody.** It doesn't matter whether they understand. They need only sit there while you say, "and then it goes back to the... oh."

## finding-exercises | Exercises

1. In the corrected program, what happens if the table has no numbers in it, and `T1` starts at 0? How would you find out without waiting for it to finish?
2. The program divides by 4, whatever `T1` was to begin with. Put that right.
3. Put a BRK in "Euclid's algorithm" from Chapter 9, and watch `A0` and `A1` on each trip. There is no NOP in it. What will you do?
4. Ask somebody to change one digit in one of your programs while you are out of the room. Find it. Then swap.

# 27 | Repairs

@epigraph Do not switch off the machine to see whether it helps. It will not, and now you have two problems. -- from the fault-finding guide

## bench | A Test Bench

Some programs need to be tried many times, with different numbers. You don't need to write the numbers into the program each time. Put a BRK at the top, one at the bottom, and a jump to go back:

```asm | A bench for trying things on
again:  BRK               ; put the numbers in A0 and A1, then type C
        CALL gcd          ; the subroutine we are trying out
        BRK               ; look at the answer, then type C
        JAL  R0, 1, again ; and round again
gcd:    MOD  T0, A0, A1   ; Euclid, from Chapter 9
        MOVE A0, A1       ; the second becomes the first
        MOVE A1, T0       ; the remainder becomes the second
        BNE  A1, R0, gcd  ; until there is no remainder
        RET               ; the answer is in A0
```

At the first BRK, the registers are waiting in data bank 3. What you may not have thought of is that you can *write* there too. When you type `C`, the program gets its registers back from those cells, including whatever you have changed:

```session | Two tries without typing anything in again
^TYPE A bench for trying things on
G 1:0200
D 3:0107
W 42F
W 1CE
C
D 3:0107
C
D 3:0107
W 64
W 4B
C
D 3:0107
```
@expect D 3:0107  0015
@expect D 3:0107  0019

`A0` is register 7, at `3:0107`, and `A1` is next to it. First we tried 1071 and 462, and got `0015`, which is 21. Then we tried 100 and 75, and got `0019`, which is 25.

Any subroutine can go on this bench. Change the CALL, and you can try it with whatever numbers you are worried about.

## detour | The Detour

The countdown in Chapter 9 prints `543210`. Suppose that you would like a space after each digit. That takes two more instructions, right in the middle, and there is no room. The obvious way is to type in the rest of the program again, two places further along, and work out all the distances afresh.

Or you can build a detour. Take out one instruction, and put a jump in its place. The jump goes to some empty piece of memory, where you do what that instruction did, and then whatever you like. At the end, jump back to the one after:

```session | Adding spaces to the countdown
^TYPE A countdown
I 1:0202
W 13 0 1 300
I 1:0300
W 12 10 0 0
W E 10 20
W 12 10 0 0
W 13 0 1 203
G 1:0200
```
@expect 5 4 3 2 1 0

The instruction at `1:0202` was the STORE that prints the digit. Now it is a jump to `1:0300`. There we have the same STORE, then a LI and another STORE to print a space, and then the jump back to `1:0203`. The rest of the program has no idea.

This is called a **patch**, after the pieces of paper that used to be glued over holes in punched tape. One patch is clever. Three make a program that nobody can follow, including you. When you have finished for the day, write it out properly on a clean coding sheet and type it in again.

## replace | When There Is No NOP

Sometimes you need to stop at an instruction that is doing a job. You can write a BRK over it, as long as you remember what was there. But then you have a small problem. `C` carries on with the instruction *after* the BRK, and the one you covered up never gets its turn.

The way out is at `3:0101`, where the monitor keeps the `PC` of a stopped program. Put the real instruction back, set the `PC` to point at it, and step:

```session | A BRK on a working instruction
^TYPE The average of four numbers
I 1:0205
W 19
G 1:0200
I 1:0205
W 1 11 11 12
D 3:0101
W 205
S
D 3:0111
```
@expect D 3:0111  000A

We covered up the ADD at `1:0205`, and the program stopped there. Then we put the ADD back, and wrote `0205` in the cell for `PC`. `S` carried out the ADD, and `T2` now holds 10, as it should. From here, `C` would run the program as if nothing had happened.

It is fiddly, and once you have done it twice you will start leaving NOPs in your loops.

You can use the same cell to start a stopped program anywhere you like. That lets you skip an instruction that is causing trouble, or go back and do something again. The machine will not ask you why.

## repairs-exercises | Exercises

1. Put the signed division from Chapter 8 on the test bench. Try it with every combination of signs.
2. Build a detour that makes the countdown ring a bell, number 7, before it stops. Which instruction will you replace?
3. Stop "Two programs at once" from Chapter 23 with the STOP button. Which of the two were you in? How can you tell?
4. Could a detour replace a *branch*? What is the difficulty, and what would you write in its place?

# 28 | Keeping Your Work

@epigraph Did you commit it? -- Mike the Sysadmin, to everybody

## evening | The End of the Evening

You have been keeping your programs on tape since Chapter 4. It works, it is cheap, and after a while you will know the first second of every cassette by heart. The disk is much faster. It doesn't need rewinding, and it holds more than you could type in a lifetime.

But nobody has put any disk tools in the monitor. Chapter 19 showed how to put instructions on the disk and get them back, so now we will use that to make two of our own. One saves your program, and the other loads it.

> If your Ripple Machine lives inside another computer, its disk is a file there, and you have to say which one when you start it: add `--disk` and a name. Without that you get a fresh disk every time, which rather defeats the purpose.

A tool like this ought to ask how long your program is. Ours doesn't. It always saves 256 instructions, from `1:0200` to `1:02FF`. The longest program in this manual is about sixty. Doing a little too much is simpler than doing exactly enough, and simple is worth a great deal, as you will see in a moment. If your program has a piece somewhere else in memory, like a detour at `1:0300`, that piece will be left behind.

Both tools live at `1:F000`, well out of the way of what they are saving.

## saver | The Saver

```asm | The saver
AT 1:F000                 ; far away from your program
        LI   T0, 17       ; the "block" cell
        LI   T1, 6        ; we will use block 6
        STORE T1, R0, T0  ; choose it
        LI   T0, 18       ; the "position" cell
        STORE R0, R0, T0  ; start at the beginning
        LI   T0, 19       ; the "data" cell
        LI   T1, 0x0200   ; the first instruction to save
        LI   T2, 0x0300   ; stop when we get here
next:   LOADC R0, PCB, T1 ; fetch an instruction
        STORE X0, R0, T0  ; write its four cells
        STORE X1, R0, T0  ; (the position moves on by itself)
        STORE X2, R0, T0  ; (and again)
        STORE X3, R0, T0  ; (and again)
        INC  T1           ; the next instruction
        BNE  T1, T2, next ; until all 256 are done
        LI   T0, 20       ; the "control" cell
        LI   T1, 4        ; commit
        STORE T1, R0, T0  ; now it is really on the disk
        RET               ; back to the monitor
```
@ret
@steps

It ends in RET and not in BRK, because it calls nothing, so it still knows the way back, and there is nothing to look at.

## loader | The Loader

The loader is the same thing the other way round:

```asm | The loader
AT 1:F000                 ; the same place: you never need both at once
        LI   T0, 17       ; the "block" cell
        LI   T1, 6        ; block 6, as before
        STORE T1, R0, T0  ; choose it
        LI   T0, 18       ; the "position" cell
        STORE R0, R0, T0  ; start at the beginning
        LI   T0, 19       ; the "data" cell
        LI   T1, 0x0200   ; where the first instruction goes
        LI   T2, 0x0300   ; stop when we get here
next:   LOAD X0, R0, T0   ; read four cells
        LOAD X1, R0, T0   ; (the position moves on by itself)
        LOAD X2, R0, T0   ; (and again)
        LOAD X3, R0, T0   ; (and again)
        STORC R0, PCB, T1 ; write the instruction
        INC  T1           ; the next place
        BNE  T1, T2, next ; until all 256 are done
        RET               ; back to the monitor
```
@ret

## overnight | Overnight

Let us see whether it works. We type in the countdown, save it, and switch the machine off. In the morning we look for the countdown, and it is gone. Then we type in the loader:

```session | Off in the evening, on in the morning
^TYPE A countdown
^TYPE The saver
G 1:F000
 ^POWER
I 1:0200
^TYPE The loader
G 1:F000
G 1:0200
```
@expect 543210
@expect NOP

The countdown came back. It had spent the night on the disk, and then four cells at a time it was read into memory by a program which, as far as it was concerned, was only moving numbers about.

>! If you load from a block where nothing was ever saved, you get zeros, and zero is HALT. You will have 256 of them. Press RESET, and check the block number.

You will have noticed the catch. To load your program, you need the loader, and the loader isn't there in the morning either. We had to type it in.

## bootstraps | What Comes First

Every computer has this problem. To load a program you need a program, so something must be there first.

People used to enter the first loader with switches on the front of the machine, as you could, every single morning. It was known as pulling yourself up by your bootstraps, which is why we still say that a computer **boots**. They kept it as short as they possibly could. Now you know why ours doesn't ask any questions.

You are luckier. Your machine already has a loader in it that nobody had to type: the one at `0:0004`, which loads from tape. So put the disk loader on a cassette, once. It has sixteen instructions, and sixteen is `10`:

```session | The tape loads the loader, and the loader loads the program
^TYPE A countdown
^TYPE The saver
G 1:F000
^TYPE The loader
 ^CASSETTE
 ^RECORD
D 3:80
W 0
W 1
W F000
W 10
G 0:3
 ^POWER
 ^REWIND
 ^PLAY
G 0:4
G 1:F000
G 1:0200
```
@deck
@expect 543210

In the morning, the monitor loaded the disk loader from the tape. Then the disk loader loaded the countdown from the disk. Nobody typed in an instruction.

Each of these is a little cleverer than the one before, and needs the one before to get started. You can go on like this. Use your loader to load something better: a longer program from another block, which knows about names, or lengths, or tables. That is exactly how the large machines do it, and there is never anything more to it than this.

Break off the tab on that cassette. Write BOOT on the label, and underline it.

## keeping-exercises | Exercises

1. Write a saver and a loader for data: 1,024 cells from `D 1:0000`.
2. Give the saver a block number in `A0`, and use the trick with `3:0107` from Chapter 27 to set it. What has to change at the start?
3. Put the saver itself on the disk, in another block, so that only the loader has to come from the tape.
4. Can you make the loader shorter than sixteen instructions? We got it down to eleven, by keeping the program in a different block. A little thought will show which one, and why.
5. Write a program that you would miss if it were gone. Save it twice.

## dayone | Where to Go from Here

That is the end of the manual. The rest is tables.

You have a machine, and you know all of it. There is no part that has been left out because it was too difficult, and nothing is going on inside that you haven't been told about. There are not many machines of which that can be said, and fewer every year.

What you do with it is your own affair. You could write a game, or a better monitor. You could teach it to understand a simpler language, so that other people needn't learn this one. You could do 21 and 21 again, for old times' sake. It will still be 42, and it will still have been quicker in your head.

It was never about the answer.

# Part VII | At the Back

Everything from here on is for looking things up. Nobody has ever read a set of reference tables from beginning to end for pleasure, and if you turn out to be the first, please write to us.

# A | Instruction Card

## card-how | How to Read It

Every instruction is four cells: the opcode, and three operands. The operands are listed in the order in which they go into the cells. The letters mean:

| Letter | What goes there |
| --- | --- |
| d | a register that receives the result |
| a, b | registers that are read |
| n | a number |
| bank, off | registers that hold a bank and an offset |
| *place* | a label: see the column on the right for what becomes of it |

Operands that are not mentioned are 0. "Signed" and "unsigned" are noted only where they make a difference.

## card-sums | Arithmetic

| Code | Instruction | What it does | Notes |
| --- | --- | --- | --- |
| `01` | `ADD d, a, b` | d = a + b | wraps |
| `0A` | `ADDI d, a, n` | d = a + n | wraps; n may be negative |
| `02` | `SUB d, a, b` | d = a − b | wraps |
| `1A` | `MUL d, a, b` | d = a × b | keeps the lower 16 bits |
| `1D` | `MULI d, a, n` | d = a × n | keeps the lower 16 bits |
| `1B` | `DIV d, a, b` | d = a ÷ b | unsigned; 0 if b is 0 |
| `1E` | `DIVI d, a, n` | d = a ÷ n | unsigned; 0 if n is 0 |
| `1C` | `MOD d, a, b` | d = the remainder of a ÷ b | unsigned; 0 if b is 0 |
| `1F` | `MODI d, a, n` | d = the remainder of a ÷ n | unsigned; 0 if n is 0 |
| `0E` | `LI d, n` | d = n | n goes in the 2nd operand |

## card-logic | Logic, Shifts and Comparisons

| Code | Instruction | What it does | Notes |
| --- | --- | --- | --- |
| `03` | `AND d, a, b` | d = a and b | bit by bit |
| `0B` | `ANDI d, a, n` | d = a and n | |
| `04` | `OR d, a, b` | d = a or b | |
| `0C` | `ORI d, a, n` | d = a or n | |
| `05` | `XOR d, a, b` | d = a exclusive-or b | |
| `0D` | `XORI d, a, n` | d = a exclusive-or n | with `FFFF`, flips every bit |
| `06` | `SLL d, a, b` | d = a shifted left by b | lowest 4 bits of b only |
| `0F` | `SLLI d, a, n` | d = a shifted left by n | 0 to 15 |
| `07` | `SRL d, a, b` | d = a shifted right by b | zeros come in; lowest 4 bits of b only |
| `10` | `SRLI d, a, n` | d = a shifted right by n | zeros come in; 0 to 15 |
| `08` | `SLT d, a, b` | d = 1 if a < b, otherwise 0 | signed |
| `09` | `SLTU d, a, b` | d = 1 if a < b, otherwise 0 | unsigned |

## card-memory | Memory

| Code | Instruction | What it does | Notes |
| --- | --- | --- | --- |
| `11` | `LOAD d, bank, off` | d = the data cell | all three operands are registers |
| `12` | `STORE a, bank, off` | the data cell = a | all three operands are registers |
| `20` | `LOADC R0, bank, off` | `X0` to `X3` = the instruction in code memory | |
| `21` | `STORC R0, bank, off` | the instruction in code memory = `X0` to `X3` | supervisor only |

## card-jumps | Branches and Jumps

| Code | Instruction | What it does | Notes |
| --- | --- | --- | --- |
| `15` | `BEQ a, b, place` | go there if a = b | *place* is a distance, counted from the branch |
| `16` | `BNE a, b, place` | go there if a and b differ | a distance |
| `17` | `BLT a, b, place` | go there if a < b | a distance; signed |
| `18` | `BGE a, b, place` | go there if a ≥ b | a distance; signed |
| `13` | `JAL d, n, place` | d = the next offset, `RAB` = this bank, then go | n is a bank number, *place* an offset |
| `14` | `JALR d, bank, off` | the same, with the destination in registers | |

If d is `R0`, JAL and JALR remember nothing, and leave `RAB` alone.

## card-machine | Running the Machine

| Code | Instruction | What it does | Notes |
| --- | --- | --- | --- |
| `00` | `HALT` | stop the whole machine; only RESET wakes it | supervisor only |
| `42` | `NOP` | nothing | |
| `19` | `BRK` | stop the program and go to the monitor, keeping the registers | supervisor only |
| `22` | `IRET` | return from a handler or a door | supervisor only |
| `23` | `CSRR d, n` | d = control register n | user programs may read 12, 26 and 28 |
| `24` | `CSRW a, n` | control register n = a | supervisor only |
| `25` | `SYSCALL` | ask the supervisor | user mode only |
| `26` | `ENTERU R0, bank, off` | start a user program | supervisor only; the map must be on |

## card-short | Shorthand

These are not instructions. They are quicker ways of writing some that are.

| You write | It means |
| --- | --- |
| `MOVE d, a` | `ADD d, a, R0` |
| `INC d` | `ADDI d, d, 1` |
| `DEC d` | `ADDI d, d, -1` |
| `CALL place` | `JAL RA, bank, offset` |
| `RET` | `JALR R0, RAB, RA` |

## card-stops | What Stops the Machine

BRK stops your program, and STOP on the front panel stops any program. Neither hurts the machine. HALT stops the machine itself, and so do these. After any of them, press RESET. Your program will still be in memory:

- an opcode that does not exist
- a LOAD or a STORE in a bank you have not got
- arriving in code memory where nothing has ever been written
- IRET or the private note, used outside a handler
- a control register that does not exist, or a value it will not accept
- a picture in mode 3 with no size, or too large for the bank
- a display mode above 4
- trouble in user mode while the door is already open, or with no spare stack

# B | Register Card

| No. | Hex | Name | Use | After a CALL |
| --- | --- | --- | --- | --- |
| 0 | `00` | `R0` | always zero | still zero |
| 1 | `01` | `PC` | offset of the current instruction | |
| 2 | `02` | `PCB` | bank of the current instruction | |
| 3 | `03` | `RA` | the way back: offset | changed |
| 4 | `04` | `RAB` | the way back: bank | changed |
| 5 | `05` | `RV0` | answer | changed |
| 6 | `06` | `RV1` | second answer | changed |
| 7 to 10 | `07` to `0A` | `A0` to `A3` | arguments | may be changed |
| 11 to 14 | `0B` to `0E` | `X0` to `X3` | an instruction, for LOADC and STORC | may be changed |
| 15 to 22 | `0F` to `16` | `T0` to `T7` | temporaries | may be changed |
| 23 to 26 | `17` to `1A` | `S0` to `S3` | saved | as you left them |
| 27 | `1B` | `SC` | scratch | may be changed |
| 28 | `1C` | `SB` | stack bank | as you left it |
| 29 | `1D` | `SP` | stack: next free place | as you left it |
| 30 | `1E` | `FP` | frame | as you left it |
| 31 | `1F` | `GP` | bank of the program's data | as you left it |

The last column is a custom and not a law, except for the first five rows.

# C | Memory Map

## map-data | Data Memory

There are four banks of {{bank}} cells each, at offsets `0000` to `{{lasthex}}`. At the monitor, use `D`.

| Where | What is there |
| --- | --- |
| `0:0000` to `0:001F` | the thirty-two magic cells (Appendix D) |
| `0:0020` to `0:0407` | the text screen, in mode 2: 25 rows of 40 |
| `0:0408` to the end of bank 0 | the monitor's |
| bank 1 | yours. By custom, a program's data (`GP`) |
| bank 2 | yours. By custom, its stack (`SB`), growing upwards |
| `3:0000` to `3:01FF` | the monitor's |
| `3:0080` to `3:0085` | for the tape: kind, bank, offset, how many, how it went, how many are done |
| `3:0100` to `3:011F` | your registers, `R0` to `GP`, while your program is stopped |
| `3:0120`, `3:0121` | where it stopped: offset and bank |
| `3:0200` to `3:03FF` | yours: one whole page |
| the rest of bank 3 | not promised to anybody |

In mode 3, the front picture starts at `0:0020`, and the back picture follows it. Together they take up twice the width times the height, and they cover the text screen and as much of bank 0 as they need. What was there comes back when your program stops.

On the text screen, the cell for a row and a column is 32 + 40 × row + column. In a picture, it is the start of the picture + width × row + column.

## map-code | Code Memory

There are two banks, each with room for {{bank}} instructions of four cells. At the monitor, use `I`. Places that nobody has written to hold NOPs.

| Where | What is there |
| --- | --- |
| `0:0000` to `0:F9FD` | the monitor's |
| `0:0003`, `0:0004` | save on tape, and load from tape. Both end in RET |
| `0:{{nearhex}}`, `0:{{lasthex}}` | yours: the last two places |
| `1:0200` | where the programs in this manual begin |
| `1:{{lasthex}}` | a RET, in case a program runs off the end of everything |

The rest of bank 1 is yours.

## map-disk | The Disk

65,536 blocks of 32,768 cells each. No block is reserved.

# D | The Outside World, Cell by Cell

## dev-cells | The Magic Cells

| Cell | Hex | Name | Store | Load |
| --- | --- | --- | --- | --- |
| 0 | `0000` | Terminal output | print the character in the lower half | 0 |
| 1 | `0001` | Terminal ready | | 1 when it can print |
| 2 | `0002` | Terminal input | | the next character, or 0; it is taken away |
| 3 | `0003` | Terminal waiting | | 1 if a character is waiting |
| 4 | `0004` | Random number | | a new one every time |
| 5 | `0005` | Random seed | set the lower half of the generator | its lower half now |
| 6 | `0006` | Screen mode | see below | the mode |
| 7 | `0007` | Screen status | | 1 ready, plus 2 shown |
| 8 | `0008` | Screen control | 1 on, 2 clear the text, 3 both | 1 if on |
| 9 | `0009` | Show | anything but 0: show it | 0 |
| 10 | `000A` | Arithmetic unit | see the supplement | 1 |
| 11 | `000B` | Front panel | for the monitor only | 0 running, 1 STOP, 2 BRK, 3 stepped |
| 12 to 15 | `000C` to `000F` | Not connected | | 0 |
| 16 | `0010` | Picture size | width in the upper half, height in the lower | the size |
| 17 | `0011` | Disk block | choose a block | 0 |
| 18 | `0012` | Disk position | choose a cell in the block | 0 |
| 19 | `0013` | Disk data | write a cell and move on | read a cell and move on |
| 20 | `0014` | Disk control | 4 commit block, 8 commit all, 16 forget error | 1 busy, 2 not committed, 16 error |
| 21 | `0015` | Interrupts pending | ring these bells as well | the bells that are ringing |
| 22 | `0016` | Interrupts enabled | the bells to answer | the same |
| 23 | `0017` | Interrupt busy | 1: acknowledge | 1 while a handler is at work |
| 24 | `0018` | Handler bank | set it | the same |
| 25 | `0019` | Handler offset | set it | the same |
| 26 | `001A` | Interrupt cause | | bell number plus 1, or 0 |
| 27 | `001B` | Form bank | set it | the same |
| 28 | `001C` | Form offset | set it | the same |
| 29 | `001D` | Post | a command number: do it | the last command |
| 30 | `001E` | Receipt | | 0 for done, or what went wrong |
| 31 | `001F` | Edition | | 1 |

| Mode | What it shows |
| --- | --- |
| 0 | nothing |
| 1 | the terminal |
| 2 | the text screen |
| 3 | the small picture, in bank 0 |
| 4 | the large picture, posted through the mailbox |

## dev-receipts | Receipts

| Receipt | Meaning |
| --- | --- |
| 0 | done |
| 1 | no such command |
| 2 | wrong edition in the first cell of the form |
| 3 | the form is filled in wrongly: its length, a size, or a cell that should be 0 |
| 4 | memory that does not exist, or the magic cells |
| 5 | the screen is in the wrong mode |
| 6 | some key events were lost |
| 7 | this machine can't do that |
| 8 | not now: it would have to wait |
| 9 | not now: the equipment is in the wrong state |
| 10 | the equipment itself failed |
| 11 | the recorder has no cassette in it |
| 12 | the wrong button is pressed on the recorder, or none, or its motor is off |
| 13 | the cassette's tab has been broken off |
| 14 | the end of the tape |
| 15 | not one of the two notes |

The monitor's tape routines leave the same numbers in `3:0084`, and three of their own: 16 (`0010`) for something that is not a recording or not the next piece of it, 17 (`0011`) when the sums don't agree, and 18 (`0012`) for a place that isn't allowed.

## dev-forms | The Forms

Cell 0 of every form is 1, for the edition. Cell 1 is the length. Numbers that take two cells have the low cell first. Cells marked with an arrow are filled in by the machine, and you may leave anything in them unless the notes say otherwise.

### Command 1: show a large picture (8 cells, mode 4)

| Cell | |
| --- | --- |
| 2, 3 | width, height |
| 4 | distance from one row to the next: at least the width |
| 5, 6 | bank and offset of the first pixel |
| 7 | 0 |

### Command 2: what can you do? (4 cells)

| Cell | |
| --- | --- |
| 2 | → abilities, one bit each: the table is in Chapter 20 |
| 3 | → the number of keys: 256 |

### Command 3: wait for the next beat. Command 4: what time is it? (8 cells)

| Cell | |
| --- | --- |
| 2, 3 | → beats so far |
| 4, 5 | → thousandths of a second so far |
| 6 | → beats in a second |
| 7 | → 0 |

### Command 5: collect events (10 cells)

| Cell | |
| --- | --- |
| 2 | how many you have room for: 1 to 64 |
| 3, 4 | bank and offset to put them, 20 cells each; not on top of the form |
| 5 | → how many there were |
| 6 | → 1 if some were lost |
| 7, 8 | → number of the latest event |
| 9 | 0 |

### Command 6: keys and pointer (28 cells)

| Cell | |
| --- | --- |
| 2 | → 1 if some events were lost; looking clears it |
| 3, 4 | → number of the latest event |
| 5 | → how the pointer moves: 0 freely, 1 captured |
| 6 | → pointer buttons that are down: 1 left, 2 right, 4 middle |
| 7 | → 4 over the picture, plus 8 attended to, plus 16 captured |
| 8, 9 | → pointer, across |
| 10, 11 | → pointer, down |
| 12 to 27 | → keys: bit k AND 15 of cell 12 + (k ÷ 16) |

### Command 7: how the pointer moves (4 cells)

| Cell | |
| --- | --- |
| 2 | 0 to let it move freely, 1 to capture it, for looking around in a game |
| 3 | 0 |

### Command 8: stopwatch. Command 9: calendar (10 cells)

| Cell | |
| --- | --- |
| 2 to 5 | → seconds, a four-cell number. The calendar counts from the start of 1970 |
| 6, 7 | → the fraction, in thousand-millionths of a second |
| 8, 9 | → how fine the clock is, in the same units |

### Command 10: rest (4 cells)

| Cell | |
| --- | --- |
| 2 | thousandths of a second: 0 to 10 |
| 3 | 0 |

### Command 11: how big is the terminal? (4 cells)

| Cell | |
| --- | --- |
| 2 | → rows. Must be 0 when you post it |
| 3 | → columns. Must be 0 when you post it |

### Command 14: print a piece of text (8 cells)

| Cell | |
| --- | --- |
| 2, 3 | bank and offset of the text |
| 4 | how many characters, up to 4,096. A zero does not end it |
| 5 | 0 |
| 6 | → how many were printed. Must be 0 when you post it |
| 7 | 0 |

### Commands 0300 and 0301: read and write the disk (12 cells)

| Cell | |
| --- | --- |
| 2, 3 | where on the disk: cell 3 is the block, and cell 2 is *twice* the position |
| 4, 5 | bank and offset in memory |
| 6, 7 | how many, up to 32,768 cells or 8,192 instructions |
| 8 | 0 for cells, 1 for half-cells, 2 to read instructions into code memory |
| 9 to 11 | 0 |

The disk counts in half-cells here, which is why the position is doubled. A run may continue from one block into the next. Writing still has to be committed, through cell 20. With 2 in cell 8, cells 4 and 5 are a bank and an offset in code memory.

### Commands 0302 and 0303: copy and fill (12 cells)

| Cell | Copy (`0302`) | Fill (`0303`) |
| --- | --- | --- |
| 2 | bank to copy from | the number to fill with |
| 3 | offset to copy from | 0 |
| 4, 5 | bank and offset to copy to | bank and offset to fill |
| 6, 7 | how many, up to 32,768 cells or 8,192 instructions | how many cells, up to 32,768 |
| 8 | 0 for cells, 2 to copy instructions into code memory | 0 |
| 9 to 11 | 0 | 0 |

### Command 0304: how much memory is there? (8 cells)

| Cell | |
| --- | --- |
| 2, 3 | → cells of data memory |
| 4, 5 | → room for instructions |
| 6 | → cells in a bank |
| 7 | → 0 |

### Command 0400: work the tape recorder (4 cells)

| Cell | |
| --- | --- |
| 2 | 0 how are things, 1 motor on to play, 2 motor on to record, 3 motor off, 4 fetch, 5 record |
| 3 | for 5, the number to record, up to 255. For 4, → the number. For 0, → the bits below |

| Bit | Meaning | Bit | Meaning |
| --- | --- | --- | --- |
| `0001` | there is a cassette | `0040` | a number is ready to fetch |
| `0002` | PLAY is pressed | `0080` | ready to record a number |
| `0004` | RECORD is pressed | `0100` | nothing is still on its way to the tape |
| `0008` | the motor is on | `0200` | something went wrong |
| `0010` | the tab has been broken off | `0400` | silence |
| `0020` | the end of the tape | | |

Starting to record puts one second of steady tone on the tape first. On a machine without a recorder, this command gets receipt 1.

### What is on a tape

There are 300 bits in a second. A 1 is a note of 2,400 hertz, and a 0 is one of 1,200. Each number from 0 to 255 is recorded as a 0, then its eight bits with the lowest first, then a 1. Whole cells go low half first.

| Part | What it holds |
| --- | --- |
| label | the characters `RIT1`, then the four cells from `3:0080`, then a check |
| each piece | its number, counting from 0, then up to 16 instructions or 64 cells, then a check |

The check is a cell worked out from everything that comes before it in the same part, with `RIT1` included. Begin with `FFFF`. For each half-cell, shift it left by 8 and XOR it in. Then eight times over: shift left by 1, and if a 1 fell off the end, XOR with `1021`.

Command 12 (better luck), 13 (cryptography), 15 (the arithmetic unit), `0100` to `0103` (the network) and those beginning with `02` (sound) are in the supplements.

## dev-example | Two Forms at Work

The disk form is the one most people get wrong the first time. This program writes four cells to block 5, starting at position 3, and then reads the third of them back in the ordinary way. The other form prints the proof:

```asm | Four cells to the disk, in one go
DATA 1:0000 1, 12, 6, 5, 1, 0x0100, 4, 0, 0, 0, 0, 0 ; write: block 5, position 3 (doubled), from 1:0100, four cells
DATA 1:0010 1, 8, 1, 0x0100, 4, 0, 0, 0 ; print: from 1:0100, four characters
DATA 1:0100 "DISK"        ; the four cells
        LI   GP, 1        ; our forms live in bank 1
        LI   A0, 0x0301   ; command: write to the disk
        LI   A1, 0x0000   ; the first form
        CALL ask          ; post it
        MOVE S0, RV0      ; keep the receipt
        LI   T0, 20       ; the "disk control" cell
        LI   T1, 4        ; commit... but which block?
        LI   T2, 17       ; the "block" cell
        LI   T3, 5        ; block 5: the form did not choose it for us
        STORE T3, R0, T2  ; so choose it
        STORE T1, R0, T0  ; and commit it
        LI   T0, 18       ; the "position" cell
        LI   T1, 5        ; position 5 is the third cell we wrote
        STORE T1, R0, T0  ; go there
        LI   T0, 19       ; the "data" cell
        LOAD S1, R0, T0   ; read it
        LI   A0, 14       ; command: print a piece of text
        LI   A1, 0x0010   ; the second form
        CALL ask          ; post it
        BRK               ; stop
ask:    LI   T0, 27       ; the first mailbox cell
        STORE GP, R0, T0  ; the form's bank
        INC  T0           ; the next cell
        STORE A1, R0, T0  ; the form's offset
        INC  T0           ; the next cell
        STORE A0, R0, T0  ; the command: this posts it
        INC  T0           ; the next cell
        LOAD RV0, R0, T0  ; the receipt
        RET               ; hand it back
```
@after S0=0 S1=83 RV0=0
@output "DISK"

Character 83 is S.

## dev-events | What an Event Looks Like

| Cell | |
| --- | --- |
| 0 | what happened: see below |
| 1 | bits: 1 went down, 2 a captured pointer moved, 4 over the picture, 8 attended to, 16 captured, 32 a text event comes with it |
| 2 | which key or button |
| 3 | the pointer buttons that are down, after this event |
| 4, 5 | the number of this event |
| 6, 7 | the beat on which it happened |
| 8, 9 and 10, 11 | where the pointer is: across, and down |
| 12, 13 and 14, 15 | how far it moved: across, and down |
| 16, 17 and 18, 19 | the wheel: across, and up. The high cell counts whole lines |

| What | Meaning | What | Meaning |
| --- | --- | --- | --- |
| 1 | a key | 6 | the picture gained or lost attention |
| 2 | the pointer moved | 7 | the pointer was captured or let go |
| 3 | a button | 8 | somebody wants to close the picture |
| 4 | the wheel | 11 | text: the character is in cells 12 and 13 |
| 5 | the pointer entered or left the picture | 12 | an editing command |

When the picture loses attention, every key that was down is reported as coming up, so nothing is left stuck.

# E | Control Registers

## csr-table | The Table

| Number | What it holds | May be written |
| --- | --- | --- |
| 0, 1 | interrupted `PC`, `PCB` | in a handler |
| 2 | interrupted enabled bells | in a handler |
| 3, 4 | timer: instructions between rings, low and high; 0 is off | yes; it starts counting afresh |
| 5 | spare stack: bank | yes, but not 0 |
| 6 | spare stack: offset; 0 for none | yes, after the bank |
| 7, 8, 9 | interrupted `SB`, `SP`, `FP` | in a handler |
| 10 | bells that are ringing | writing a bit stops that bell |
| 11 | edition of the interrupt rules: 2 | no |
| 12 | edition of the map rules: 1 | no |
| 13 | map: 0 off, 1 on, 3 on with the supervisor's window | yes |
| 14, 15 | data map: bank and offset | yes |
| 16, 17 | code map: bank and offset | yes |
| 18, 19 | supervisor's window: first and last bank | yes |
| 20, 21 | the door: bank and offset | yes |
| 22 | why the door was opened | no |
| 23, 24 | the address that caused it: bank and offset | no |
| 25 | interrupted mode: 0 supervisor, 1 user | in a handler |
| 26 | the mode now | no |
| 27 | always reads 0 | 1 forgets old lookups, 3 forgets them for code as well |
| 28 | what the MMU can do: 1 banks, 2 pages, 4 arithmetic from user mode | no |

## csr-reasons | Why the Door Was Opened

| Reason | Meaning | 23 and 24 hold |
| --- | --- | --- |
| 0 | it was an interrupt, not the door | |
| 1 | SYSCALL | 0 |
| 2 | may not read | the address it wanted |
| 3 | may not write | the address it wanted |
| 4 | may not run | the address it wanted |
| 5 | forbidden instruction | where it was |
| 6 | no such instruction | where it was |

## csr-map | What Is Allowed, in a Map

| Value | Meaning | Value | Meaning |
| --- | --- | --- | --- |
| 1 | in use | 16 | user programs may use it |
| 2 | reading | 32 | divided into pages |
| 4 | writing | 64 | free for the supervisor's own use |
| 8 | running | | |

Useful sums: 23 for data, 19 for data that may only be read, 25 for code, 55 for a data bank divided into pages.

# F | Characters, Colours and Keys

## chars | Characters

These are the numbers for the terminal and for the lower half of a text screen cell. The text screen shows 0 as a space, and anything else that is not in the table as a full stop.

@characters

On the terminal, 10 starts a new line, 8 is Backspace, 9 is Tab and 27 is Escape.

## chart | Colours

For the text screen, as digits. The background is the first digit and the character the second.

| Digit | Colour | Digit | Colour | Digit | Colour | Digit | Colour |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `0` | black | `4` | brown | `8` | red | `C` | blue |
| `1` | dark blue | `5` | dark grey | `9` | orange | `D` | indigo |
| `2` | dark purple | `6` | light grey | `A` | yellow | `E` | pink |
| `3` | dark green | `7` | white | `B` | green | `F` | peach |

For pictures, red is worth 2048 a step (0 to 31), green 32 (0 to 63) and blue 1 (0 to 31).

## keys | Keys

These numbers belong to keys, not to characters. They are used by mailbox commands 5 and 6.

| Key | No. | Key | No. | Key | No. |
| --- | --- | --- | --- | --- | --- |
| A to Z | 4 to 29 | `=` | 46 | Insert | 73 |
| 1 to 9 | 30 to 38 | `[` | 47 | Home | 74 |
| 0 | 39 | `]` | 48 | Page Up | 75 |
| Return | 40 | `\` | 49 | Delete | 76 |
| Escape | 41 | `;` | 51 | End | 77 |
| Backspace | 42 | `'` | 52 | Page Down | 78 |
| Tab | 43 | Backquote | 53 | Right | 79 |
| Space | 44 | `,` | 54 | Left | 80 |
| `-` | 45 | `.` | 55 | Down | 81 |
| F1 to F12 | 58 to 69 | `/` | 56 | Up | 82 |
| Caps Lock | 57 | | | | |

| Key | Left | Right |
| --- | --- | --- |
| Control | 224 | 228 |
| Shift | 225 | 229 |
| Alt | 226 | 230 |
| Command | 227 | 231 |

The keys of a separate number pad are 84 to 88 for `/`, `*`, `-`, `+` and Enter, then 89 to 97 for 1 to 9, 98 for 0 and 99 for the point.

# G | A Blank Coding Sheet

Fill in the right-hand side first. Photocopy as many as you need, and then a few more.

@blanksheet 24

# H | Every Program in the Book

All of them were run on a Ripple Machine while the book was being made. If one doesn't work on yours, look for the comma you left out. If you didn't leave out a comma, we would very much like to hear from you.

@programs

# Colophon

The device on the title page is older than the Institute. It is a complete program. If it finds nothing, it does nothing. If it finds something, it adds one, takes it away again, and continues.

The Institute was founded some time later, when it was realised that somebody ought to take responsibility for it.
