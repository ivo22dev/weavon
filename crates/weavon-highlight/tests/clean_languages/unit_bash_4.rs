use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/operands of test expressions 1"#,
        r#"bash"#,
        false,
        r#"[ ! -f x ]
[ -f x -a -d y ]
[ -f x -o -d y ]
[[ -f x && -d y ]]
[[ -f x || -d y ]]
[[ ! -f x ]]
[ x -f ]
[ x = -f ]
[ x -eq -f ]
[[ ( -f x ) ]]
[ \( -f x \) ]
[ "x" -f y ]
[ $x -f y ]
[ -f$x ]
[ -f"x" ]
[ -fx ]
[ -f-x ]
[ -f=x ]
[ x -nt y -f z ]
[ -f x ] --a
[ x ] >out --a
[ x ] 2>&1 --a
[ x ] || y
( [ x ] )
{ [ x ] }
[ x ] then
if [ x ] then
[ x ]x --a"#,
        r#"bu	[
--	 
ot	!
--	 
ot	-f
--	 x 
bu	]

bu	[
--	 
ot	-f
--	 x 
ot	-a
--	 
ot	-d
--	 y 
bu	]

bu	[
--	 
ot	-f
--	 x 
ot	-o
--	 
ot	-d
--	 y 
bu	]

kw	[[
--	 
ot	-f
--	 x 
kw	&&
--	 
ot	-d
--	 y 
kw	]]

kw	[[
--	 
ot	-f
--	 x 
kw	||
--	 
ot	-d
--	 y 
kw	]]

kw	[[
--	 
ot	!
--	 
ot	-f
--	 x 
kw	]]

bu	[
--	 x -f 
bu	]

bu	[
--	 x 
ot	=
--	 -f 
bu	]

bu	[
--	 x 
ot	-eq
--	 -f 
bu	]

kw	[[
--	 
op	(
--	 
ot	-f
--	 x 
op	)
--	 
kw	]]

bu	[
--	 
dt	\\(
--	 -f x 
er	\\)
--	 
ex	]

bu	[
--	 
st	"x"
--	 -f y 
bu	]

bu	[
--	 
va	$x
--	 -f y 
bu	]

bu	[
--	 -f
va	$x
--	 
bu	]

bu	[
--	 -f
st	"x"
--	 
bu	]

bu	[
--	 -fx 
bu	]

bu	[
--	 -f-x 
bu	]

bu	[
--	 -f=x 
bu	]

bu	[
--	 x 
ot	-nt
--	 y 
er	-f
--	 
ex	z
--	 ]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

bu	[
--	 x 
bu	]
--	 
op	>
--	out 
ex	--a

bu	[
--	 x 
bu	]
--	 
dv	2
op	>&
dv	1
--	 
ex	--a

bu	[
--	 x 
bu	]
--	 
kw	||
--	 
ex	y

kw	(
--	 
bu	[
--	 x 
bu	]
--	 
kw	)

kw	{
--	 
bu	[
--	 x 
bu	]
--	 
kw	}

bu	[
--	 x 
bu	]
--	 
cf	then

cf	if
--	 
bu	[
--	 x 
bu	]
--	 
cf	then

bu	[
--	 x ]x --a

"#,
    ),
    (
        r#"bash/operands of test expressions 2"#,
        r#"bash"#,
        false,
        r#"[ x ]] --a"#,
        r#"bu	[
--	 x ]] --a

"#,
    ),
    (
        r#"bash/operands of test expressions 3"#,
        r#"bash"#,
        false,
        r#"[[ x ] --a"#,
        r#"kw	[[
--	 x ] --a

"#,
    ),
    (
        r#"bash/operands of test expressions 4"#,
        r#"bash"#,
        false,
        r#"[[ x ]]x --a"#,
        r#"kw	[[
--	 x ]]x --a

"#,
    ),
    (
        r#"bash/operands of test expressions 5"#,
        r#"bash"#,
        false,
        r#"[ x ]
[ x ] # c
[ x ] `y`
[ x ] {a,b}
[ x ] ./y --z
[[ -n "$1" ]] && y --z"#,
        r#"bu	[
--	 x 
bu	]

bu	[
--	 x 
bu	]
--	 
co	# c

bu	[
--	 x 
bu	]
--	 
kw	`
ex	y
kw	`

bu	[
--	 x 
bu	]
--	 
dt	{a
op	,
dt	b}

bu	[
--	 x 
bu	]
--	 
ex	./y
--	 
at	--z

kw	[[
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

"#,
    ),
    (
        r#"bash/states of test expressions"#,
        r#"bash"#,
        false,
        r#"[ x y ]
[ x y z ]
[ x y z w ]
[ x y z w v ]
[ -f x y ]
[ -f x y z ]
[ -f x -a y ]
[ -f x -o -d y ]
[ x -a y ]
[ x = y -a -f z ]
[ x = y -o z = w ]
[ x = y z ]
[ ! x ]
[ ! x = y ]
[ ! ! -f x ]
[ -f ! x ]
[ x ! y ]
[ x = ! ]
[ -f -f ]
[ -f -a ]
[ -n "$x" -a -z "$y" ]
[ "$a" = "$b" ]
[ "$a" != "$b" -o -n "$c" ]
[[ x y ]]
[[ x == y && -f z ]]
[[ x == y -a -f z ]]
[[ -f x -a -d y ]]
[[ x -f ]]
[[ ( x ) ]]
[[ ( -f x ) && ( -d y ) ]]
[[ ! -f x ]]
[[ x = y z ]]
[[ x < y ]]
[[ -f x ]] && [[ -d y ]]
[ -f x ] && [ -d y ]
[ $# -eq 0 ]
[ "$1" == "-h" ]
[ -z "${x:-}" ]
[ x -nt y -f z ] w
[ x -nt y z ]
[ x -nt y z ] w
[ x -nt y -a z ]
[ x -nt y ; z"#,
        r#"bu	[
--	 x y 
bu	]

bu	[
--	 x y z 
bu	]

bu	[
--	 x y z 
er	w
--	 
ex	]

bu	[
--	 x y z 
er	w
--	 
ex	v
--	 ]

bu	[
--	 
ot	-f
--	 x 
er	y
--	 
ex	]

bu	[
--	 
ot	-f
--	 x 
er	y
--	 
ex	z
--	 ]

bu	[
--	 
ot	-f
--	 x 
ot	-a
--	 y 
bu	]

bu	[
--	 
ot	-f
--	 x 
ot	-o
--	 
ot	-d
--	 y 
bu	]

bu	[
--	 x -a y 
bu	]

bu	[
--	 x 
ot	=
--	 y 
ot	-a
--	 
ot	-f
--	 z 
bu	]

bu	[
--	 x 
ot	=
--	 y 
ot	-o
--	 z 
ot	=
--	 w 
bu	]

bu	[
--	 x 
ot	=
--	 y 
er	z
--	 
ex	]

bu	[
--	 
ot	!
--	 x 
bu	]

bu	[
--	 
ot	!
--	 x 
ot	=
--	 y 
bu	]

bu	[
--	 
ot	!
--	 ! -f x 
bu	]

bu	[
--	 
ot	-f
--	 ! 
er	x
--	 
ex	]

bu	[
--	 x ! y 
bu	]

bu	[
--	 x 
ot	=
--	 ! 
bu	]

bu	[
--	 
ot	-f
--	 -f 
bu	]

bu	[
--	 
ot	-f
--	 -a 
bu	]

bu	[
--	 
ot	-n
--	 
st	"
va	$x
st	"
--	 
ot	-a
--	 
ot	-z
--	 
st	"
va	$y
st	"
--	 
bu	]

bu	[
--	 
st	"
va	$a
st	"
--	 
ot	=
--	 
st	"
va	$b
st	"
--	 
bu	]

bu	[
--	 
st	"
va	$a
st	"
--	 
ot	!=
--	 
st	"
va	$b
st	"
--	 
ot	-o
--	 
ot	-n
--	 
st	"
va	$c
st	"
--	 
bu	]

kw	[[
--	 x y 
kw	]]

kw	[[
--	 x 
ot	==
--	 y 
kw	&&
--	 
ot	-f
--	 z 
kw	]]

kw	[[
--	 x 
ot	==
--	 y 
er	-a
--	 
ex	-f
--	 z ]]

kw	[[
--	 
ot	-f
--	 x -a -d 
er	y
--	 
ex	]]

kw	[[
--	 x -f 
kw	]]

kw	[[
--	 
op	(
--	 x 
op	)
--	 
kw	]]

kw	[[
--	 
op	(
--	 
ot	-f
--	 x 
op	)
--	 
kw	&&
--	 
op	(
--	 
ot	-d
--	 y 
op	)
--	 
kw	]]

kw	[[
--	 
ot	!
--	 
ot	-f
--	 x 
kw	]]

kw	[[
--	 x 
ot	=
--	 y 
er	z
--	 
ex	]]

kw	[[
--	 x 
ot	<
--	 y 
kw	]]

kw	[[
--	 
ot	-f
--	 x 
kw	]]
--	 
kw	&&
--	 
kw	[[
--	 
ot	-d
--	 y 
kw	]]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
kw	&&
--	 
bu	[
--	 
ot	-d
--	 y 
bu	]

bu	[
--	 
va	$#
--	 
ot	-eq
--	 0 
bu	]

bu	[
--	 
st	"
va	$1
st	"
--	 
ot	==
--	 
st	"-h"
--	 
bu	]

bu	[
--	 
ot	-z
--	 
st	"
va	${x
op	:-
va	}
st	"
--	 
bu	]

bu	[
--	 x 
ot	-nt
--	 y 
er	-f
--	 
ex	z
--	 ] w

bu	[
--	 x 
ot	-nt
--	 y 
er	z
--	 
ex	]

bu	[
--	 x 
ot	-nt
--	 y 
er	z
--	 
ex	]
--	 w

bu	[
--	 x 
ot	-nt
--	 y 
ot	-a
--	 z 
bu	]

bu	[
--	 x 
ot	-nt
--	 y 
er	;
--	 
ex	z

"#,
    ),
    (
        r#"bash/transitions of test expressions 1"#,
        r#"bash"#,
        false,
        r#"[ -f ]
[ ! ]
[ x = ]
[ ]
[[ ]]
[ x > y ]
[ x \< y ]
[ x < y ]
[ x >y ]
[[ x =~ ^a ]] y
[[ x =~ a b ]]
[[ x =~ a ]] && y
[ x"#,
        r#"bu	[
--	 
ot	-f
--	 
bu	]

bu	[
--	 
ot	!
--	 
bu	]

bu	[
--	 x 
ot	=
--	 
bu	]

bu	[
--	 
bu	]

kw	[[
--	 
kw	]]

bu	[
--	 x 
er	>
--	 y 
bu	]

bu	[
--	 x 
dt	\\<
--	 y 
bu	]

bu	[
--	 x 
er	<
--	 y 
bu	]

bu	[
--	 x 
er	>
--	y 
bu	]

kw	[[
--	 x 
ot	=~
--	 
pp	^
ss	a
--	 
kw	]]
--	 
ex	y

kw	[[
--	 x 
ot	=~
--	 
ss	a
--	 
er	b
--	 
ex	]]

kw	[[
--	 x 
ot	=~
--	 
ss	a
--	 
kw	]]
--	 
kw	&&
--	 
ex	y

bu	[
--	 x

"#,
    ),
    (
        r#"bash/transitions of test expressions 2"#,
        r#"bash"#,
        false,
        r#"[ -f x"#,
        r#"bu	[
--	 
ot	-f
--	 x

"#,
    ),
    (
        r#"bash/transitions of test expressions 3"#,
        r#"bash"#,
        false,
        r#"[ x = y ] && z
[ x -eq 1 ] || y
[ `x` = y ]
[ $(x) = y ]
[ x = y ]; z
[ x = y ]x
[ x = y]"#,
        r#"bu	[
--	 x 
ot	=
--	 y 
bu	]
--	 
kw	&&
--	 
ex	z

bu	[
--	 x 
ot	-eq
--	 1 
bu	]
--	 
kw	||
--	 
ex	y

bu	[
--	 
kw	`
ex	x
kw	`
--	 
ot	=
--	 y 
bu	]

bu	[
--	 
va	$(
ex	x
va	)
--	 
ot	=
--	 y 
bu	]

bu	[
--	 x 
ot	=
--	 y 
bu	]
kw	;
--	 
ex	z

bu	[
--	 x 
ot	=
--	 y 
er	]x

bu	[
--	 x 
ot	=
--	 y]

"#,
    ),
];
