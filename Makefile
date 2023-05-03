##
## EPITECH PROJECT, 2023
## Makefile
## File description:
## makefile
##

NAME	=	raytracer

CP		=	cp

all:
	cargo build
	cargo run

clean:
	cargo clean

fclean: clean
	$(RM) $(NAME)

re:	fclean all

.PHONY:	all re
