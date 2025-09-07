import datetime
# datetime is from this: https://www.w3schools.com/python/python_datetime.asp
# I have a good stack overflow here on how to output into a file: https://stackoverflow.com/questions/7152762/how-to-redirect-print-output-to-a-file

def mknote():
    thingtodo = input("Hello Callum, what would you like to do? ")
    date = datetime.datetime.now()
    filename = date.strftime("%d-%m-%Y")
    
    with open(f"/home/callum/Documents/Coding/Python/Todo/Reminders/{filename}.md", "a") as filetowrite:
        filetowrite.write(f"- [ ] {thingtodo}\n")

# thingtodo is the input from the user on what they'd like to do later.
# I want a banner for it. 
# In later versions I could ask whether the user would like it put into Obsidian or something. 
