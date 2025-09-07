# markdone.py
The markdone function will work by reading out all the files and their contents and assign the contents of all the files to a variable.
That variable will contain a tuple of all the lines.
Each index in the tuple needs to be unpacked. 
The index will assign all the data from the variable (containing both finished and unfinished tasks (denoted by "- [ ] " and "- [x] ") which will need to be seperated.) 
Once the tuple is unpacked, the startswith() function can sort between the files that begin with "- [ ]" and "- [x]" by checking for the prior, then assigning it to a new variable which then creates a new tuple. 
I can then use a for loop to then seperate the new variable out into its contents and seperate it into index and content. 
The user can then use the index to mark the note as done. 
They could do this through an input() function, where if the choice said is equal
# readnote.py
I should make it so that it opens one file at a time. I can make it so it prints out the names of all .md files and then gives the user an option from an enumerated index. 
For readnote, I will use a for function to run through every note in the path with the funciton os.listdir().
With an if statement and endswith(".md"), I will join the path of the Reminders directory and the name of the notes and enumerate the files with an index and name. The user can then make a choice and it will then open and readlines() the file selected. 
It could then offer to run again, but I'll work on that another time. 

