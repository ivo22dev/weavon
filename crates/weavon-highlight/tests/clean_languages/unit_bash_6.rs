use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/redirection targets with quotes"#,
        r#"bash"#,
        false,
        r#"weavon completions zsh > "${fpath[1]}/_weavon"
> remote: Counting objects: 75, done.
> From https://{% data variables.product.product_url %}/OCTOCAT
x > "${a[1]}/b"
x > "a"/b
x > $a/b"#,
        r#"ex	weavon
--	 completions zsh 
op	>
--	 
st	"
va	${fpath
op	[
dv	1
op	]
va	}
st	/_weavon"

op	>
--	 remote: 
ex	Counting
--	 objects: 75, done.

op	>
--	 From 
ex	https://{%
--	 data variables.product.product_url %}/OCTOCAT

ex	x
--	 
op	>
--	 
st	"
va	${a
op	[
dv	1
op	]
va	}
st	/b"

ex	x
--	 
op	>
--	 
st	"a"
--	/b

ex	x
--	 
op	>
--	 
va	$a
--	/b

"#,
    ),
    (
        r#"bash/array indexes"#,
        r#"bash"#,
        false,
        r#"echo ${a[1]}
echo ${a[12]x}
echo ${a[i+1]}
echo ${a[$i]}
echo ${a[1a]}
echo ${a[-1]}
echo ${#a[1]}"#,
        r#"bu	echo
--	 
va	${a
op	[
dv	1
op	]
va	}

bu	echo
--	 
va	${a
op	[
dv	12
op	]
er	x
va	}

bu	echo
--	 
va	${a
op	[
--	i+1
op	]
va	}

bu	echo
--	 
va	${a
op	[
va	$i
op	]
va	}

bu	echo
--	 
va	${a
op	[
dv	1
--	a
op	]
va	}

bu	echo
--	 
va	${a
op	[
--	-1
op	]
va	}

bu	echo
--	 
va	${
op	#
va	a
op	[
dv	1
op	]
va	}

"#,
    ),
    (
        r#"bash/parameter operators"#,
        r#"bash"#,
        false,
        r#"echo ${x@Q}
echo ${x y}
echo ${x[1]@Q}
echo ${!x*}
echo ${!x@}
echo ${x.y}
echo ${x[1]x}
echo ${x~}
echo ${x[1]:2}
echo ${x[1]#a}"#,
        r#"bu	echo
--	 
va	${x
op	@
va	Q}

bu	echo
--	 
va	${x
er	 y
va	}

bu	echo
--	 
va	${x
op	[
dv	1
op	]@
va	Q}

bu	echo
--	 
va	${
op	!
va	x
op	*
va	}

bu	echo
--	 
va	${
op	!
va	x
op	@
va	}

bu	echo
--	 
va	${x
er	.y
va	}

bu	echo
--	 
va	${x
op	[
dv	1
op	]
er	x
va	}

bu	echo
--	 
va	${x
er	~
va	}

bu	echo
--	 
va	${x
op	[
dv	1
op	]:
dv	2
va	}

bu	echo
--	 
va	${x
op	[
dv	1
op	]#
--	a
va	}

"#,
    ),
    (
        r#"bash/parameter expansions 1"#,
        r#"bash"#,
        false,
        r#"echo ${x} ${x:-a} ${x:=a} ${x:+a} ${x:?a} ${x-a} ${x=a} ${x+a} ${x?a}
echo ${#x} ${#x[@]} ${x[@]} ${x[*]} ${!x} ${!x[@]}
echo ${x#a} ${x##a} ${x%a} ${x%%a} ${x/a/b} ${x//a/b} ${x/#a/b} ${x/%a/b}
echo ${x^} ${x^^} ${x,} ${x,,} ${x:1} ${x:1:2} ${x: -1} ${x:(-1)}
echo ${1} ${10} ${@} ${*} ${#} ${?} ${$} ${!} ${-} ${_}
echo ${x[i]} ${x[$i]} ${x[i+1]} ${x["a"]} ${x[1]:-a} ${x[@]:1:2}
echo "${x}" "${x:-$y}" "${x[0]}" "${#x[@]}"
echo ${x"#,
        r#"bu	echo
--	 
va	${x}
--	 
va	${x
op	:-
--	a
va	}
--	 
va	${x
op	:=
--	a
va	}
--	 
va	${x
op	:+
--	a
va	}
--	 
va	${x
op	:?
--	a
va	}
--	 
va	${x
op	-
--	a
va	}
--	 
va	${x
op	=
--	a
va	}
--	 
va	${x
op	+
--	a
va	}
--	 
va	${x
op	?
--	a
va	}

bu	echo
--	 
va	${
op	#
va	x}
--	 
va	${
op	#
va	x
op	[@]
va	}
--	 
va	${x
op	[@]
va	}
--	 
va	${x
op	[*]
va	}
--	 
va	${
op	!
va	x}
--	 
va	${
op	!
va	x
op	[@]
va	}

bu	echo
--	 
va	${x
op	#
--	a
va	}
--	 
va	${x
op	##
--	a
va	}
--	 
va	${x
op	%
--	a
va	}
--	 
va	${x
op	%%
--	a
va	}
--	 
va	${x
op	/
ss	a
op	/
--	b
va	}
--	 
va	${x
op	//
ss	a
op	/
--	b
va	}
--	 
va	${x
op	/#
ss	a
op	/
--	b
va	}
--	 
va	${x
op	/%
ss	a
op	/
--	b
va	}

bu	echo
--	 
va	${x
op	^
va	}
--	 
va	${x
op	^^
va	}
--	 
va	${x
op	,
va	}
--	 
va	${x
op	,,
va	}
--	 
va	${x
op	:
dv	1
va	}
--	 
va	${x
op	:
dv	1
op	:
dv	2
va	}
--	 
va	${x
op	:
--	 -
dv	1
va	}
--	 
va	${x
op	:
--	(-
dv	1
--	)
va	}

bu	echo
--	 
va	${1}
--	 
va	${10}
--	 
va	${@}
--	 
va	${*}
--	 
va	${
op	#
va	}
--	 
va	${?}
--	 
va	${$}
--	 
va	${!}
--	 
va	${-}
--	 
va	${_}

bu	echo
--	 
va	${x
op	[
--	i
op	]
va	}
--	 
va	${x
op	[
va	$i
op	]
va	}
--	 
va	${x
op	[
--	i+1
op	]
va	}
--	 
va	${x
op	[
st	"a"
op	]
va	}
--	 
va	${x
op	[
dv	1
op	]:-
--	a
va	}
--	 
va	${x
op	[@]:
dv	1
op	:
dv	2
va	}

bu	echo
--	 
st	"
va	${x}
st	"
--	 
st	"
va	${x
op	:-
va	$y}
st	"
--	 
st	"
va	${x
op	[
dv	0
op	]
va	}
st	"
--	 
st	"
va	${
op	#
va	x
op	[@]
va	}
st	"

bu	echo
--	 
va	${x

"#,
    ),
    (
        r#"bash/parameter expansions 2"#,
        r#"bash"#,
        false,
        r#"echo ${}
echo ${x:}
echo ${x@P} ${x@a} ${!x@} ${!x*} ${x[0]@Q}"#,
        r#"bu	echo
--	 
va	${}

bu	echo
--	 
va	${x
op	:
va	}

bu	echo
--	 
va	${x
op	@
va	P}
--	 
va	${x
op	@
va	a}
--	 
va	${
op	!
va	x
op	@
va	}
--	 
va	${
op	!
va	x
op	*
va	}
--	 
va	${x
op	[
dv	0
op	]@
va	Q}

"#,
    ),
    (
        r#"bash/brace lists in parameter words"#,
        r#"bash"#,
        false,
        r#"echo ${x:-{a,b}/c}
echo ${x:-{a,b}c}
echo ${x:-{1..3}c}
echo ${x:-a{b,c}d}
echo ${x#{a,b}}
echo ${x:-{a,b}}"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	{a,b
va	}
--	/c}

bu	echo
--	 
va	${x
op	:-
--	{a,b
va	}
--	c}

bu	echo
--	 
va	${x
op	:-
--	{1..3
va	}
--	c}

bu	echo
--	 
va	${x
op	:-
--	a{b,c
va	}
--	d}

bu	echo
--	 
va	${x
op	#
--	{a,b
va	}
--	}

bu	echo
--	 
va	${x
op	:-
--	{a,b
va	}
--	}

"#,
    ),
    (
        r#"bash/line continuations 1"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 2"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 3"#,
        r#"bash"#,
        false,
        r#"echo a/b\"#,
        r#"bu	echo
--	 a/b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 4"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a*\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a
pp	*
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 5"#,
        r#"bash"#,
        false,
        r#"echo ${x#a/\"#,
        r#"bu	echo
--	 
va	${x
op	#
--	a/
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 6"#,
        r#"bash"#,
        false,
        r#"echo ${x#a\"#,
        r#"bu	echo
--	 
va	${x
op	#
--	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 7"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b\ \"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b\\ 
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 8"#,
        r#"bash"#,
        false,
        r#"echo ${x/a*b/c}
echo ${x/a?b/c}
echo ${x//*/c}
echo ${x/[ab]/c}
echo ${x/a\*b/c}
echo ${x/*}
echo ${x/a\"#,
        r#"bu	echo
--	 
va	${x
op	/
ss	a
pp	*
ss	b
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
ss	a
pp	?
ss	b
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	//
pp	*
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
ss	[ab]
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
ss	a
dt	\\*
ss	b
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
pp	*
va	}

bu	echo
--	 
va	${x
op	/
ss	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 9"#,
        r#"bash"#,
        false,
        r#"echo ${x/a/b\"#,
        r#"bu	echo
--	 
va	${x
op	/
ss	a
op	/
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 10"#,
        r#"bash"#,
        false,
        r#"echo ${x:1\"#,
        r#"bu	echo
--	 
va	${x
op	:
dv	1
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 11"#,
        r#"bash"#,
        false,
        r#"echo ${x[a\"#,
        r#"bu	echo
--	 
va	${x
op	[
--	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 12"#,
        r#"bash"#,
        false,
        r#"x --a=b\"#,
        r#"ex	x
--	 
at	--a
op	=
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 13"#,
        r#"bash"#,
        false,
        r#"x >a/b\"#,
        r#"ex	x
--	 
op	>
--	a/b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 14"#,
        r#"bash"#,
        false,
        r#"x a*b\"#,
        r#"ex	x
--	 a
pp	*
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 15"#,
        r#"bash"#,
        false,
        r#"x [ab]c\"#,
        r#"ex	x
--	 
pp	[
ss	ab
pp	]
--	c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 16"#,
        r#"bash"#,
        false,
        r#"echo "${x:-a\"#,
        r#"bu	echo
--	 
st	"
va	${x
op	:-
--	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 17"#,
        r#"bash"#,
        false,
        r#"echo ${x/a/*\"#,
        r#"bu	echo
--	 
va	${x
op	/
ss	a
op	/
pp	*
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 18"#,
        r#"bash"#,
        false,
        r#"echo ${x:-$(a\"#,
        r#"bu	echo
--	 
va	${x
op	:-
va	$(
ex	a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 19"#,
        r#"bash"#,
        false,
        r#"echo ${x^^\"#,
        r#"bu	echo
--	 
va	${x
op	^^
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 20"#,
        r#"bash"#,
        false,
        r#"echo ${x/a*b?c}
echo ${x/#a*}
echo ${x/%*b}
echo ${x:-a/{b,c}d}
echo ${x:-a*{b,c\ d}
echo ${x:-{1..3}\ c}
x <you> --bind 0\"#,
        r#"bu	echo
--	 
va	${x
op	/
ss	a
pp	*
ss	b
pp	?
ss	c
va	}

bu	echo
--	 
va	${x
op	/#
ss	a
pp	*
va	}

bu	echo
--	 
va	${x
op	/%
pp	*
ss	b
va	}

bu	echo
--	 
va	${x
op	:-
--	a/{b,c
va	}
--	d}

bu	echo
--	 
va	${x
op	:-
--	a
pp	*
--	{b,c\\ d
va	}

bu	echo
--	 
va	${x
op	:-
--	{1..3
va	}
dt	\\ 
--	c}

ex	x
--	 
op	<
--	you
op	>
--	 --bind 0
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 21"#,
        r#"bash"#,
        false,
        r#"x <in --opt\"#,
        r#"ex	x
--	 
op	<
--	in 
at	--opt
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 22"#,
        r#"bash"#,
        false,
        r#"x >out a --opt\"#,
        r#"ex	x
--	 
op	>
--	out a 
at	--opt
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 23"#,
        r#"bash"#,
        false,
        r#"x <in; y --opt\"#,
        r#"ex	x
--	 
op	<
--	in
kw	;
--	 
ex	y
--	 
at	--opt
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 24"#,
        r#"bash"#,
        false,
        r#"x <<< a --opt\"#,
        r#"ex	x
--	 
op	<<<
--	 a 
at	--opt
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 25"#,
        r#"bash"#,
        false,
        r#"x <in $a --c\"#,
        r#"ex	x
--	 
op	<
--	in 
va	$a
--	 
at	--c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 26"#,
        r#"bash"#,
        false,
        r#"x <in {a,b} --c\"#,
        r#"ex	x
--	 
op	<
--	in 
dt	{a
op	,
dt	b}
--	 
at	--c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 27"#,
        r#"bash"#,
        false,
        r#"x <in # c\"#,
        r#"ex	x
--	 
op	<
--	in 
co	# c\\

"#,
    ),
    (
        r#"bash/line continuations 28"#,
        r#"bash"#,
        false,
        r#"x <you> a\ b\"#,
        r#"ex	x
--	 
op	<
--	you
op	>
--	 a\\ b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 29"#,
        r#"bash"#,
        false,
        r#"x > a\ b c\ d\"#,
        r#"ex	x
--	 
op	>
--	 a\\ b c
dt	\\ 
--	d
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 30"#,
        r#"bash"#,
        false,
        r#"x > $a\ b\"#,
        r#"ex	x
--	 
op	>
--	 
va	$a
dt	\\ 
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 31"#,
        r#"bash"#,
        false,
        r#"x >a*\ b\"#,
        r#"ex	x
--	 
op	>
--	a
pp	*
dt	\\ 
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 32"#,
        r#"bash"#,
        false,
        r#"x >-a\ b\"#,
        r#"ex	x
--	 
op	>
--	-a\\ b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 33"#,
        r#"bash"#,
        false,
        r#"x >a$(b)\ c\"#,
        r#"ex	x
--	 
op	>
--	a
va	$(
ex	b
va	)
dt	\\ 
--	c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 34"#,
        r#"bash"#,
        false,
        r#"x >	a\ b\"#,
        r#"ex	x
--	 
op	>
--	\ta\\ b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 35"#,
        r#"bash"#,
        false,
        r#"x >a b --c\"#,
        r#"ex	x
--	 
op	>
--	a b 
at	--c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 36"#,
        r#"bash"#,
        false,
        r#"x <>a\ b c\ d\"#,
        r#"ex	x
--	 
op	<>
--	a\\ b c
dt	\\ 
--	d
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 37"#,
        r#"bash"#,
        false,
        r#"x <a> <b> --c\"#,
        r#"ex	x
--	 
op	<
--	a
op	>
--	 
op	<
--	b
op	>
--	 --c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 38"#,
        r#"bash"#,
        false,
        r#"x <a>\"#,
        r#"ex	x
--	 
op	<
--	a
op	>
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 39"#,
        r#"bash"#,
        false,
        r#"[ -f x ] --a\"#,
        r#"bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 40"#,
        r#"bash"#,
        false,
        r#"[ --opt ]\"#,
        r#"bu	[
--	 --opt ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 41"#,
        r#"bash"#,
        false,
        r#"[[ -opt N ]]\"#,
        r#"kw	[[
--	 -opt N ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 42"#,
        r#"bash"#,
        false,
        r#"[ a\ b ]\"#,
        r#"bu	[
--	 a
dt	\\ 
--	b ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 43"#,
        r#"bash"#,
        false,
        r#"[ -f x ] && y --z\"#,
        r#"bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
kw	&&
--	 
ex	y
--	 
at	--z
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 44"#,
        r#"bash"#,
        false,
        r#"[[ x ]] "y" --z\"#,
        r#"kw	[[
--	 x 
kw	]]
--	 
st	"y"
--	 
at	--z
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 45"#,
        r#"bash"#,
        false,
        r#"[ x ] 1\"#,
        r#"bu	[
--	 x 
bu	]
--	 
ex	1
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 46"#,
        r#"bash"#,
        false,
        r#"[[ x ]]	--a\"#,
        r#"kw	[[
--	 x 
kw	]]
--	\t
ex	--a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 47"#,
        r#"bash"#,
        false,
        r#"[[ x == --a ]]\"#,
        r#"kw	[[
--	 x 
ot	==
--	 --a 
er	]]\\

"#,
    ),
    (
        r#"bash/line continuations 48"#,
        r#"bash"#,
        false,
        r#"[ ! -f x ]\"#,
        r#"bu	[
--	 
ot	!
--	 
ot	-f
--	 x 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 49"#,
        r#"bash"#,
        false,
        r#"[[ -f x && -d y ]]\"#,
        r#"kw	[[
--	 
ot	-f
--	 x 
kw	&&
--	 
ot	-d
--	 y ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 50"#,
        r#"bash"#,
        false,
        r#"[ x -f ]\"#,
        r#"bu	[
--	 x -f ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 51"#,
        r#"bash"#,
        false,
        r#"[[ ( -f x ) ]]\"#,
        r#"kw	[[
--	 
op	(
--	 
ot	-f
--	 x 
op	)
--	 ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 52"#,
        r#"bash"#,
        false,
        r#"[ $x -f y ]\"#,
        r#"bu	[
--	 
va	$x
--	 -f y 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 53"#,
        r#"bash"#,
        false,
        r#"[ -fx ]\"#,
        r#"bu	[
--	 -fx ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 54"#,
        r#"bash"#,
        false,
        r#"[ x -nt y -f z ]\"#,
        r#"bu	[
--	 x 
ot	-nt
--	 y 
er	-f
--	 
ex	z
--	 ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 55"#,
        r#"bash"#,
        false,
        r#"[ x ] 2>&1 --a\"#,
        r#"bu	[
--	 x 
bu	]
--	 
dv	2
op	>&
dv	1
--	 
ex	--a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 56"#,
        r#"bash"#,
        false,
        r#"[ x ]x --a\"#,
        r#"bu	[
--	 x ]x --a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 57"#,
        r#"bash"#,
        false,
        r#"[[ x ]]x --a\"#,
        r#"kw	[[
--	 x ]]x --a
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 58"#,
        r#"bash"#,
        false,
        r#"[ x ] `y`\"#,
        r#"bu	[
--	 x 
bu	]
--	 
kw	`
ex	y
kw	`
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 59"#,
        r#"bash"#,
        false,
        r#"[[ -n "$1" ]] && y --z\"#,
        r#"kw	[[
--	 
ot	-n
--	 
st	"
va	$1
st	"
--	 
kw	]]
--	 
kw	&&
--	 
ex	y
--	 
at	--z
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 60"#,
        r#"bash"#,
        false,
        r#"echo ${x/a\/b/c\ d} e\"#,
        r#"bu	echo
--	 
va	${x
op	/
ss	a
dt	\\/
ss	b
op	/
--	c
dt	\\ 
--	d
va	}
--	 e
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 61"#,
        r#"bash"#,
        false,
        r#"x >a}b\ c\"#,
        r#"ex	x
--	 
op	>
--	a}b\\ c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 62"#,
        r#"bash"#,
        false,
        r#"x >[a\ b\"#,
        r#"ex	x
--	 
op	>
--	[a
dt	\\ 
--	b
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 63"#,
        r#"bash"#,
        false,
        r#"case a/b\ c in x) y;; esac\"#,
        r#"cf	case
--	 a/b
dt	\\ 
--	c 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 64"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b}c\ d}\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b
va	}
--	c
dt	\\ 
--	d}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 65"#,
        r#"bash"#,
        false,
        r#"echo ${x:-$(a/b\ c)}\"#,
        r#"bu	echo
--	 
va	${x
op	:-
va	$(
ex	a/b\\ c
va	)}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 66"#,
        r#"bash"#,
        false,
        r#"echo ${x:-[a]b\ c}\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	[a]b
dt	\\ 
--	c
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 67"#,
        r#"bash"#,
        false,
        r#"x > \ a b\ c\"#,
        r#"ex	x
--	 
op	>
--	 
dt	\\ 
--	a b
dt	\\ 
--	c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 68"#,
        r#"bash"#,
        false,
        r#"[b]c x\"#,
        r#"ex	[b]c
--	 x
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 69"#,
        r#"bash"#,
        false,
        r#"done\ x\"#,
        r#"cf	done
ex	\\ x
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 70"#,
        r#"bash"#,
        false,
        r#"case\ x in y) z;; esac\"#,
        r#"cf	case
dt	\\ 
--	x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 71"#,
        r#"bash"#,
        false,
        r#"x >&-\"#,
        r#"ex	x
--	 
op	>&
--	-
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 72"#,
        r#"bash"#,
        false,
        r#"case a\ b in x) y;; esac\"#,
        r#"cf	case
--	 a
dt	\\ 
--	b 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac
dt	\\

"#,
    ),
];
