use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"issue 231/plain text after a glob"#,
        r#"bash"#,
        false,
        r#"x a]b\ c
x ]b\ c
x a}b\ c
x }b\ c
x a{b}c\ d
x a*b{c}\ d
x a*b{c,d}\ e
x a*b}c\ d
x a*b]c\ d
x a*b~c\ d
x a*b=c\ d
x a*b#c\ d
x a*b-c\ d
x *b\ c
x **b\ c
x a*\\b
x --f=a*b\ c
X=a*b\ c y
echo ${x:-a*b\ c}
echo ${x:-a*b}c\ d
echo ${x:-[a]b\ c}
x >#a b\ c
x >\ a b\ c
x > \ a b\ c
x >a\ b*c\ d
x a/b*c\ d
x a[b]c/d*e\ f
case $x in a*b\ c) y;; esac
x $(a*b\ c)
x `a*b\ c`
x [b]c\ d e*f\ g h\ i"#,
        r#"ex	x
--	 a]b
dt	\\ 
--	c

ex	x
--	 ]b
dt	\\ 
--	c

ex	x
--	 a}b
dt	\\ 
--	c

ex	x
--	 }b
dt	\\ 
--	c

ex	x
--	 a{b}c
dt	\\ 
--	d

ex	x
--	 a
pp	*
--	b{c}\\ d

ex	x
--	 a
pp	*
--	b
dt	{c
op	,
dt	d}\\ 
--	e

ex	x
--	 a
pp	*
--	b}c\\ d

ex	x
--	 a
pp	*
--	b]c\\ d

ex	x
--	 a
pp	*
--	b~c\\ d

ex	x
--	 a
pp	*
--	b=c\\ d

ex	x
--	 a
pp	*
--	b#c\\ d

ex	x
--	 a
pp	*
--	b-c\\ d

ex	x
--	 
pp	*
--	b\\ c

ex	x
--	 
pp	**
--	b\\ c

ex	x
--	 a
pp	*
dt	\\\\
--	b

ex	x
--	 
at	--f
op	=
--	a
pp	*
--	b\\ c

va	X
op	=
--	a
pp	*
--	b\\ c 
ex	y

bu	echo
--	 
va	${x
op	:-
--	a
pp	*
--	b\\ c
va	}

bu	echo
--	 
va	${x
op	:-
--	a
pp	*
--	b
va	}
--	c
dt	\\ 
--	d

bu	echo
--	 
va	${x
op	:-
--	[a]b
dt	\\ 
--	c
va	}

ex	x
--	 
op	>
co	#a b\\ c

ex	x
--	 
op	>
dt	\\ 
--	a b
dt	\\ 
--	c

ex	x
--	 
op	>
--	 
dt	\\ 
--	a b
dt	\\ 
--	c

ex	x
--	 
op	>
--	a\\ b
pp	*
--	c\\ d

ex	x
--	 a/b
pp	*
--	c\\ d

ex	x
--	 a
pp	[
ss	b
pp	]
--	c/d
pp	*
--	e\\ f

cf	case
--	 
va	$x
--	 
kw	in
--	 
ss	a
pp	*
ss	b
dt	\\ 
ss	c
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

ex	x
--	 
va	$(
ex	a*b\\ c
va	)

ex	x
--	 
kw	`
ex	a*b\\ c
kw	`

ex	x
--	 
pp	[
ss	b
pp	]
--	c\\ d e
pp	*
--	f\\ g h
dt	\\ 
--	i

"#,
    ),
    (
        r#"issue 231/redirections in assignment values 1"#,
        r#"bash"#,
        false,
        r#"X=<dir> y
X=<dir>
X=<dir> y z
X=<dir>; y
X=< y
X=<dir y
X=a<b y
X=1 y
X=1 y z
X=a>b y
X=>dir y
X=a <b y
X=<(y) z
X=<<EOF y"#,
        r#"va	X
op	=<
--	dir
op	>
--	 y

va	X
op	=<
--	dir
op	>

va	X
op	=<
--	dir
op	>
--	 y 
ex	z

va	X
op	=<
--	dir
op	>
kw	;
--	 
ex	y

va	X
op	=<
--	 y

va	X
op	=<
--	dir 
ex	y

va	X
op	=
--	a
op	<
--	b 
ex	y

va	X
op	=
--	1 
ex	y

va	X
op	=
--	1 
ex	y
--	 z

va	X
op	=
--	a
op	>
--	b 
ex	y

va	X
op	=>
--	dir 
ex	y

va	X
op	=
--	a 
op	<
--	b 
ex	y

va	X
op	=<(
ex	y
op	)
--	 
ex	z

va	X
op	=<<EOF
--	 y

"#,
    ),
    (
        r#"issue 231/redirections in assignment values 2"#,
        r#"bash"#,
        false,
        r#"X+=<dir> y
X[1]=<dir> y
local X=<dir> y
x X=<dir> y
X=$(<dir) y
X=<dir> --y
X=<dir>y z
X=>a y
X=<dir>&& y
X=<dir> >out y"#,
        r#"va	X
op	+=<
--	dir
op	>
--	 y

va	X
op	[
dv	1
op	]=<
--	dir
op	>
--	 y

bu	local
--	 
va	X
op	=<
--	dir
op	>
--	 y

ex	x
--	 X=
op	<
--	dir
op	>
--	 y

va	X
op	=
va	$(
op	<
--	dir
va	)
--	 
ex	y

va	X
op	=<
--	dir
op	>
--	 --y

va	X
op	=<
--	dir
op	>
--	y 
ex	z

va	X
op	=>
--	a 
ex	y

va	X
op	=<
--	dir
op	>&
kw	&
--	 
ex	y

va	X
op	=<
--	dir
op	>
--	 
op	>
--	out 
ex	y

"#,
    ),
    (
        r#"issue 231/redirection targets in arguments"#,
        r#"bash"#,
        false,
        r#"x <you> --bind 0
x <you --bind 0
x < in --opt
x <in --opt
x > out --opt
x >out --opt
x >out a --opt
x 2>err --opt
x <in -o
x <in a -o
x <in; y --opt
x <in | y --opt
x >&2 --opt
x <<< a --opt
x <(y) --opt
x &>o --opt
x >>o --opt
x --a <in --b
x --a=<in --b
x a <in "b" --c
x <in $a --c
x <in a\ b
x <in [a] --c
x <in {a,b} --c
x <in `y` --c
x <in $(y) --c
x <in # c
x < in > out --opt
x <you> -b 0
x <you> a\ b
x <you> 'q' -b"#,
        r#"ex	x
--	 
op	<
--	you
op	>
--	 --bind 0

ex	x
--	 
op	<
--	you 
at	--bind
--	 0

ex	x
--	 
op	<
--	 in 
at	--opt

ex	x
--	 
op	<
--	in 
at	--opt

ex	x
--	 
op	>
--	 out 
at	--opt

ex	x
--	 
op	>
--	out 
at	--opt

ex	x
--	 
op	>
--	out a 
at	--opt

ex	x
--	 
dv	2
op	>
--	err 
at	--opt

ex	x
--	 
op	<
--	in 
at	-o

ex	x
--	 
op	<
--	in a 
at	-o

ex	x
--	 
op	<
--	in
kw	;
--	 
ex	y
--	 
at	--opt

ex	x
--	 
op	<
--	in 
kw	|
--	 
ex	y
--	 
at	--opt

ex	x
--	 
op	>&
dv	2
--	 
at	--opt

ex	x
--	 
op	<<<
--	 a 
at	--opt

ex	x
--	 
op	<(
ex	y
op	)
--	 
at	--opt

ex	x
--	 
op	&>
--	o 
at	--opt

ex	x
--	 
op	>>
--	o 
at	--opt

ex	x
--	 
at	--a
--	 
op	<
--	in 
at	--b

ex	x
--	 
at	--a
op	=<
--	in 
at	--b

ex	x
--	 a 
op	<
--	in 
st	"b"
--	 
at	--c

ex	x
--	 
op	<
--	in 
va	$a
--	 
at	--c

ex	x
--	 
op	<
--	in a
dt	\\ 
--	b

ex	x
--	 
op	<
--	in 
pp	[
ss	a
pp	]
--	 
at	--c

ex	x
--	 
op	<
--	in 
dt	{a
op	,
dt	b}
--	 
at	--c

ex	x
--	 
op	<
--	in 
kw	`
ex	y
kw	`
--	 
at	--c

ex	x
--	 
op	<
--	in 
va	$(
ex	y
va	)
--	 
at	--c

ex	x
--	 
op	<
--	in 
co	# c

ex	x
--	 
op	<
--	 in 
op	>
--	 out 
at	--opt

ex	x
--	 
op	<
--	you
op	>
--	 -b 0

ex	x
--	 
op	<
--	you
op	>
--	 a\\ b

ex	x
--	 
op	<
--	you
op	>
--	 
st	'q'
--	 
at	-b

"#,
    ),
    (
        r#"issue 231/redirection targets and command words"#,
        r#"bash"#,
        false,
        r#"x > a\ b c\ d
x >a\ b c\ d
x >a$b c
x > $a\ b
x > "a" b\ c
x >a"b"\ c
x >a*\ b
x >a{b,c}\ d
x > a[b]\ c
x >-a\ b
x >--a b\ c
x >a`b`\ c
x >a$(b)\ c
x >a${b}\ c
x >a/b\ c d\ e
x >	a\ b
x >a#b c\ d
x >a=b\ c
x >a b --c
x 2> a\ b c\ d
x >>a\ b c\ d
x &>a\ b c\ d
x >|a\ b c\ d
x <>a\ b c\ d
x >&a\ b c\ d
x <<<a\ b c\ d
>a\ b x
> a x --y
>a\ b x\ y
<you> --bind 0
x --a <b> --c
x <a> <b> --c
x <a> b <c> --d
x <a> "b" --c
x <a>
x <a> 
x a\ b x
a\ b x
cp\ x y
x; c\ d
x; c\ d e
x; ./c\ d e"#,
        r#"ex	x
--	 
op	>
--	 a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>
--	a
va	$b
--	 c

ex	x
--	 
op	>
--	 
va	$a
dt	\\ 
--	b

ex	x
--	 
op	>
--	 
st	"a"
--	 b
dt	\\ 
--	c

ex	x
--	 
op	>
--	a
st	"b"
dt	\\ 
--	c

ex	x
--	 
op	>
--	a
pp	*
dt	\\ 
--	b

ex	x
--	 
op	>
--	a
dt	{b
op	,
dt	c}\\ 
--	d

ex	x
--	 
op	>
--	 a
pp	[
ss	b
pp	]
dt	\\ 
--	c

ex	x
--	 
op	>
--	-a\\ b

ex	x
--	 
op	>
--	--a b
dt	\\ 
--	c

ex	x
--	 
op	>
--	a
kw	`
ex	b
kw	`
dt	\\ 
--	c

ex	x
--	 
op	>
--	a
va	$(
ex	b
va	)
dt	\\ 
--	c

ex	x
--	 
op	>
--	a
va	${b}
dt	\\ 
--	c

ex	x
--	 
op	>
--	a/b\\ c d
dt	\\ 
--	e

ex	x
--	 
op	>
--	\ta\\ b

ex	x
--	 
op	>
--	a#b c
dt	\\ 
--	d

ex	x
--	 
op	>
--	a=b\\ c

ex	x
--	 
op	>
--	a b 
at	--c

ex	x
--	 
dv	2
op	>
--	 a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>>
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	&>
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>|
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	<>
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>&
--	a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	<<<
--	a
dt	\\ 
--	b c
dt	\\ 
--	d

op	>
--	a\\ b 
ex	x

op	>
--	 a 
ex	x
--	 
at	--y

op	>
--	a\\ b 
ex	x\\ y

op	<
--	you
op	>
--	 --bind 
ex	0

ex	x
--	 
at	--a
--	 
op	<
--	b
op	>
--	 --c

ex	x
--	 
op	<
--	a
op	>
--	 
op	<
--	b
op	>
--	 --c

ex	x
--	 
op	<
--	a
op	>
--	 b 
op	<
--	c
op	>
--	 --d

ex	x
--	 
op	<
--	a
op	>
--	 
st	"b"
--	 
at	--c

ex	x
--	 
op	<
--	a
op	>

ex	x
--	 
op	<
--	a
op	>
--	 

ex	x
--	 a
dt	\\ 
--	b x

ex	a\\ b
--	 x

fu	cp
dt	\\ 
--	x y

ex	x
kw	;
--	 
ex	c\\ d

ex	x
kw	;
--	 
ex	c\\ d
--	 e

ex	x
kw	;
--	 
ex	./c\\ d
--	 e

"#,
    ),
    (
        r#"issue 231/globs at the start of a redirection target"#,
        r#"bash"#,
        false,
        r#"x > *a b
>*a x
> *a x
> ?a x
> [a] x
>[a] x
x >[a] b
x > *
> * x
x >*.txt y
x > a*b c
> a*b c
>a* x
>{a,b} x
>{1..2} x
x >{a,b} y
>\ a x
x 2>*a b"#,
        r#"ex	x
--	 
op	>
--	 
pp	*
--	a b

op	>
ex	*a
--	 x

op	>
--	 
ex	*a
--	 x

op	>
--	 
ex	?a
--	 x

op	>
--	 
ex	[a]
--	 x

op	>
ex	[a]
--	 x

ex	x
--	 
op	>
pp	[
ss	a
pp	]
--	 b

ex	x
--	 
op	>
--	 
pp	*

op	>
--	 
ex	*
--	 x

ex	x
--	 
op	>
pp	*
--	.txt y

ex	x
--	 
op	>
--	 a
pp	*
--	b c

op	>
--	 a
pp	*
--	b 
ex	c

op	>
--	a
pp	*
--	 
ex	x

op	>
dt	{a
op	,
dt	b}
--	 x

op	>
--	{1..2} 
ex	x

ex	x
--	 
op	>
dt	{a
op	,
dt	b}
--	 y

op	>
dt	\\ 
--	a 
ex	x

ex	x
--	 
dv	2
op	>
pp	*
--	a b

"#,
    ),
    (
        r#"issue 231/brackets that open no glob class"#,
        r#"bash"#,
        false,
        r#"t [--hours N]
t [--quick]
t [-q]
t [-q N]
t [--a N] --b
t [--a N] -b c
t [--a] [--b N] --c
t [a b] --c
t [a b]
t [a
t [a --b
t [ --b ]
t [-a|--b]
t [--a=N]
t [--a=N M]
t [--a\ b]
t [--a "b"]
t [--a $b]
t [--a N]x --c
t [--a N]; y --c
t [--a N] | y --c
t x[--a N] --c
t [[--a N]] --c
t [] --c
t ] --c
t [a]b --c
t [a] --c
t [--a N
t [--a N] [--b] --c
t [--a {b,c}] --d
t [-a N] -b
[ -f x ]
[ -f x ] --a
[[ --opt N ]]
[[ -f x ]] --a"#,
        r#"ex	t
--	 [--hours N]

ex	t
--	 
pp	[--
ss	quick
pp	]

ex	t
--	 
pp	[-
ss	q
pp	]

ex	t
--	 [-q N]

ex	t
--	 [--a N] 
at	--b

ex	t
--	 [--a N] 
at	-b
--	 c

ex	t
--	 
pp	[--
ss	a
pp	]
--	 [--b N] 
at	--c

ex	t
--	 [a b] 
at	--c

ex	t
--	 [a b]

ex	t
--	 [a

ex	t
--	 [a 
at	--b

ex	t
--	 [ 
at	--b
--	 ]

ex	t
--	 [-a
kw	|
ex	--b]

ex	t
--	 
pp	[--
ss	a=N
pp	]

ex	t
--	 [--a=N M]

ex	t
--	 
pp	[--
ss	a
dt	\\ 
ss	b
pp	]

ex	t
--	 [--a 
st	"b"
--	]

ex	t
--	 [--a 
va	$b
--	]

ex	t
--	 [--a N]x 
at	--c

ex	t
--	 [--a N]
kw	;
--	 
ex	y
--	 
at	--c

ex	t
--	 [--a N] 
kw	|
--	 
ex	y
--	 
at	--c

ex	t
--	 x[--a N] 
at	--c

ex	t
--	 [[--a N]] 
at	--c

ex	t
--	 [] 
at	--c

ex	t
--	 ] 
at	--c

ex	t
--	 
pp	[
ss	a
pp	]
--	b 
at	--c

ex	t
--	 
pp	[
ss	a
pp	]
--	 
at	--c

ex	t
--	 [--a N

ex	t
--	 [--a N] 
pp	[--
ss	b
pp	]
--	 
at	--c

ex	t
--	 [--a 
dt	{b
op	,
dt	c}
--	] 
at	--d

ex	t
--	 [-a N] 
at	-b

bu	[
--	 
ot	-f
--	 x 
bu	]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

kw	[[
--	 --opt N 
kw	]]

kw	[[
--	 
ot	-f
--	 x 
kw	]]
--	 
ex	--a

"#,
    ),
];
