#include <stdio.h>
#include <stdlib.h>
#include <time.h>

int main(){
	srand(time(NULL));
	int rwallpaper = rand() % 3 + 1;
	// Sets a random number which will be assigned to all wallpapers.
	char wallpaper[48];
	if(rwallpaper == 1) {
	sprintf(wallpaper, "feh --bg-fill /home/callum/Pictures/Wallpapers/kou-11-1.jpg");
	} else if (rwallpaper == 2) {
	sprintf(wallpaper, "feh --bg-fill /home/callum/Pictures/Wallpapers/kou-11.jpg");
	} else {
	sprintf(wallpaper, "feh --bg-fill /home/callum/Pictures/Wallpapers/kou-11-2.jpg");
	}
	system(wallpaper);
	return 0;
}
