use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"issue 231/the reported lines and escapes after options"#,
        r#"bash"#,
        false,
        r#"x --f ~/a\ b
X=<dir> y
x <you> --bind 0
t [--hours N]
cp a\ b c
x -f ~/a\ b
x --f a\ b
x --f=a\ b
x -f\ b
x --f\ b c
x --f a\ b --g c\ d
x --f "a b" c\ d
x a\ b --f c\ d
x --f a\nb
x --f \$HOME
x --f a\ b; y c\ d
x --f a\ b | y c\ d
x --f
x c\ d"#,
        r#"ex	x
--	 
at	--f
--	 ~/a\\ b

va	X
op	=<
--	dir
op	>
--	 y

ex	x
--	 
op	<
--	you
op	>
--	 --bind 0

ex	t
--	 [--hours N]

fu	cp
--	 a
dt	\\ 
--	b c

ex	x
--	 
at	-f
--	 ~/a\\ b

ex	x
--	 
at	--f
--	 a
dt	\\ 
--	b

ex	x
--	 
at	--f
op	=
--	a
dt	\\ 
--	b

ex	x
--	 
at	-f\\ b

ex	x
--	 
at	--f\\ b
--	 c

ex	x
--	 
at	--f
--	 a
dt	\\ 
--	b 
at	--g
--	 c
dt	\\ 
--	d

ex	x
--	 
at	--f
--	 
st	"a b"
--	 c
dt	\\ 
--	d

ex	x
--	 a
dt	\\ 
--	b 
at	--f
--	 c
dt	\\ 
--	d

ex	x
--	 
at	--f
--	 a
dt	\\n
--	b

ex	x
--	 
at	--f
--	 
dt	\\$
--	HOME

ex	x
--	 
at	--f
--	 a
dt	\\ 
--	b
kw	;
--	 
ex	y
--	 c
dt	\\ 
--	d

ex	x
--	 
at	--f
--	 a
dt	\\ 
--	b 
kw	|
--	 
ex	y
--	 c
dt	\\ 
--	d

ex	x
--	 
at	--f

ex	x
--	 c
dt	\\ 
--	d

"#,
    ),
    (
        r#"issue 231/escapes in a path after a tilde"#,
        r#"bash"#,
        false,
        r#"x ~/a\ b
x ~ a\ b
x ~/a b\ c
x a~/b\ c
x ~a\ b
x --f ~ a\ b
x ~/a\ b c\ d
x ~/a\ b; y c\ d
x ~/a$b\ c
x "~/a\ b"
x ~/a\ b --g
x ~/a/b
x ~/a\$b
x ~/a\nb
x --f=~/a\ b
x a/~/b\ c
x ./a\ b
x /a\ b
x a=~/b\ c
cd ~/a\ b
X=~/a\ b"#,
        r#"ex	x
--	 ~/a\\ b

ex	x
--	 ~ a
dt	\\ 
--	b

ex	x
--	 ~/a b
dt	\\ 
--	c

ex	x
--	 a~/b\\ c

ex	x
--	 ~a
dt	\\ 
--	b

ex	x
--	 
at	--f
--	 ~ a
dt	\\ 
--	b

ex	x
--	 ~/a\\ b c
dt	\\ 
--	d

ex	x
--	 ~/a\\ b
kw	;
--	 
ex	y
--	 c
dt	\\ 
--	d

ex	x
--	 ~/a
va	$b
dt	\\ 
--	c

ex	x
--	 
st	"~/a\\ b"

ex	x
--	 ~/a\\ b 
at	--g

ex	x
--	 ~/a/b

ex	x
--	 ~/a\\$b

ex	x
--	 ~/a\\nb

ex	x
--	 
at	--f
op	=
--	~/a\\ b

ex	x
--	 a/~/b\\ c

ex	x
--	 ./a\\ b

ex	x
--	 /a\\ b

ex	x
--	 a=~/b\\ c

bu	cd
--	 ~/a\\ b

va	X
op	=
--	~/a\\ b

"#,
    ),
    (
        r#"issue 231/the characters of a path 1"#,
        r#"bash"#,
        false,
        r#"x a\ b/c
x a\ b/c\ d
x a/b\ c/d\ e
x a/b*\ c
x a/b?\ c
x a/{b,c}\ d
x a/{1..2}\ d
x a/[b]\ c
x a/"b"\ c
x a/'b'\ c
x a/$b\ c
x a/${b}\ c
x a/$(b)\ c
x a/`b`\ c
x a/b\ c*d
x a/b\ c{d,e}
x a/b\ c[d]
x a/b\ c$d
x /\ c
x a/\ c
x a/b\\c
x a/b\"#,
        r#"ex	x
--	 a\\ b/c

ex	x
--	 a\\ b/c\\ d

ex	x
--	 a/b\\ c/d\\ e

ex	x
--	 a/b
pp	*
dt	\\ 
--	c

ex	x
--	 a/b
pp	?
dt	\\ 
--	c

ex	x
--	 a/
dt	{b
op	,
dt	c}\\ 
--	d

ex	x
--	 a/{1..2}\\ d

ex	x
--	 a/
pp	[
ss	b
pp	]
dt	\\ 
--	c

ex	x
--	 a/
st	"b"
dt	\\ 
--	c

ex	x
--	 a/
st	'b'
dt	\\ 
--	c

ex	x
--	 a/
va	$b
dt	\\ 
--	c

ex	x
--	 a/
va	${b}
dt	\\ 
--	c

ex	x
--	 a/
va	$(
ex	b
va	)
dt	\\ 
--	c

ex	x
--	 a/
kw	`
ex	b
kw	`
dt	\\ 
--	c

ex	x
--	 a/b\\ c
pp	*
--	d

ex	x
--	 a/b\\ c
dt	{d
op	,
dt	e}

ex	x
--	 a/b\\ c
pp	[
ss	d
pp	]

ex	x
--	 a/b\\ c
va	$d

ex	x
--	 /\\ c

ex	x
--	 a/\\ c

ex	x
--	 a/b\\\\c

ex	x
--	 a/b
dt	\\

"#,
    ),
    (
        r#"issue 231/the characters of a path 2"#,
        r#"bash"#,
        false,
        r#"x a/b=c\ d
x a/b:c\ d
x a/b-c\ d
x a/b@c\ d
x a/b%c\ d
x a/b,c\ d
x a/b+c\ d
x a/b!c\ d
x a/b~c\ d
x a/b^c\ d
x a/b.c\ d
x .\ a
x ~\ a
x a~\ b"#,
        r#"ex	x
--	 a/b=c\\ d

ex	x
--	 a/b:c\\ d

ex	x
--	 a/b-c\\ d

ex	x
--	 a/b@c\\ d

ex	x
--	 a/b%c\\ d

ex	x
--	 a/b,c\\ d

ex	x
--	 a/b+c\\ d

ex	x
--	 a/b!c\\ d

ex	x
--	 a/b~c\\ d

ex	x
--	 a/b^c\\ d

ex	x
--	 a/b.c\\ d

ex	x
--	 .
dt	\\ 
--	a

ex	x
--	 ~
dt	\\ 
--	a

ex	x
--	 a~
dt	\\ 
--	b

"#,
    ),
    (
        r#"issue 231/the ends of a path 1"#,
        r#"bash"#,
        false,
        r#"x {1..2}\ d
x a{1..2}\ d
x {1..2}/a\ b
x a/{1..2}
x a/{1..2}b\ c
x a/{1..2} c\ d
x a/{b}\ c
x a/{b\ c
x a/}b\ c
x a/b}c\ d
x a/b]c\ d
x a/b#c\ d
x a/b(c\ d"#,
        r#"ex	x
--	 
dt	{
dv	1
dt	..
dv	2
dt	}\\ 
--	d

ex	x
--	 a
dt	{
dv	1
dt	..
dv	2
dt	}\\ 
--	d

ex	x
--	 
dt	{
dv	1
dt	..
dv	2
dt	}
--	/a\\ b

ex	x
--	 a/{1..2}

ex	x
--	 a/{1..2}b\\ c

ex	x
--	 a/{1..2} c
dt	\\ 
--	d

ex	x
--	 a/{b}\\ c

ex	x
--	 a/{b\\ c

ex	x
--	 a/}b\\ c

ex	x
--	 a/b}c\\ d

ex	x
--	 a/b]c\\ d

ex	x
--	 a/b#c\\ d

ex	x
--	 a/b
er	(
ex	c\\ d

"#,
    ),
    (
        r#"issue 231/the ends of a path 2"#,
        r#"bash"#,
        false,
        r#"x a/b)c\ d
x a/b&c\ d
x a/b<c\ d
x a*b/c\ d
x a$b/c\ d
x a\ b\ c/d
x a"b"/c\ d
x -a/b\ c
x --f/a\ b
x --f a/b\ c
./a\ b x
~/a\ b x
a/b\ c x
x a/b\ c\"#,
        r#"ex	x
--	 a/b
er	)
ex	c\\ d

ex	x
--	 a/b
kw	&
ex	c\\ d

ex	x
--	 a/b
op	<
--	c\\ d

ex	x
--	 a
pp	*
--	b/c\\ d

ex	x
--	 a
va	$b
--	/c\\ d

ex	x
--	 a\\ b\\ c/d

ex	x
--	 a
st	"b"
--	/c\\ d

ex	x
--	 
at	-a
--	/b\\ c

ex	x
--	 
at	--f
--	/a\\ b

ex	x
--	 
at	--f
--	 a/b\\ c

ex	./a\\ b
--	 x

ex	~/a\\ b
--	 x

ex	a/b\\ c
--	 x

ex	x
--	 a/b\\ c
dt	\\

"#,
    ),
    (
        r#"issue 231/the ends of a path 3"#,
        r#"bash"#,
        false,
        r#"x /
x a/
x a/b/c\ d/e
x a/b\	c
x a/b\é c
x é/b\ c
x a/b;c\ d
x a/b|c\ d
x a/b{c,d}\ e
x a/b[c]\ d
X=a/b\ c y
x <a/b\ c d\ e"#,
        r#"ex	x
--	 /

ex	x
--	 a/

ex	x
--	 a/b/c\\ d/e

ex	x
--	 a/b\\\tc

ex	x
--	 a/b\\é c

ex	x
--	 é/b\\ c

ex	x
--	 a/b
kw	;
ex	c\\ d

ex	x
--	 a/b
kw	|
ex	c\\ d

ex	x
--	 a/b
dt	{c
op	,
dt	d}\\ 
--	e

ex	x
--	 a/b
pp	[
ss	c
pp	]
dt	\\ 
--	d

va	X
op	=
--	a/b\\ c 
ex	y

ex	x
--	 
op	<
--	a/b\\ c d
dt	\\ 
--	e

"#,
    ),
    (
        r#"issue 231/paths and targets in other contexts"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b} c\ d
echo ${x:-a/b\ c} d
echo ${x/a\/b/c\ d} e
X=(a/b\ c d\ e)
echo $(a/b\ c d\ e)
echo `a/b\ c d\ e`
echo "a/b\ c"
echo a/b[c d\ e
echo a/[--x y]
echo a/b[c]d\ e
x >a[b] c\ d
x >a]b\ c
x >a}b\ c
x >{a}\ b
x >{1..2}\ b
x >[a\ b
x >a/{b,c}\ d
x >a{1..2}\ b
>$a x
>"a" x
>a$b x
>a* x
>a{b,c} x
> a\ b x
x [#a
t [$a --b
t [a/b\ c --d]
for f in a/b\ c; do x; done
case a/b\ c in x) y;; esac
x --f=a/b\ c --g
x --f=a/b\ c\ d e\ f
x a/b\ c=d\ e
x a/b\ \ c
x a/b\\\ c
X=a/b\ c\ d e\ f
x a/b\"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b
va	}
--	 c
dt	\\ 
--	d

bu	echo
--	 
va	${x
op	:-
--	a/b\\ c
va	}
--	 d

bu	echo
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

va	X
op	=
va	(
--	a/b\\ c d
dt	\\ 
--	e
va	)

bu	echo
--	 
va	$(
ex	a/b\\ c
--	 d
dt	\\ 
--	e
va	)

bu	echo
--	 
kw	`
ex	a/b\\ c
--	 d
dt	\\ 
--	e
kw	`

bu	echo
--	 
st	"a/b\\ c"

bu	echo
--	 a/b[c d
dt	\\ 
--	e

bu	echo
--	 a/[--x y]

bu	echo
--	 a/b
pp	[
ss	c
pp	]
--	d\\ e

ex	x
--	 
op	>
--	a
pp	[
ss	b
pp	]
--	 c
dt	\\ 
--	d

ex	x
--	 
op	>
--	a]b\\ c

ex	x
--	 
op	>
--	a}b\\ c

ex	x
--	 
op	>
--	{a}\\ b

ex	x
--	 
op	>
--	{1..2}\\ b

ex	x
--	 
op	>
--	[a
dt	\\ 
--	b

ex	x
--	 
op	>
--	a/
dt	{b
op	,
dt	c}\\ 
--	d

ex	x
--	 
op	>
--	a{1..2}\\ b

op	>
va	$a
--	 
ex	x

op	>
st	"a"
--	 
ex	x

op	>
--	a
va	$b
--	 
ex	x

op	>
--	a
pp	*
--	 
ex	x

op	>
--	a
dt	{b
op	,
dt	c}
--	 
ex	x

op	>
--	 a\\ b 
ex	x

ex	x
--	 [#a

ex	t
--	 [
va	$a
--	 
at	--b

ex	t
--	 [a/b\\ c 
at	--d]

cf	for
--	 f 
kw	in
--	 a/b\\ c
kw	;
--	 
cf	do
--	 
ex	x
kw	;
--	 
cf	done

cf	case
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

ex	x
--	 
at	--f
op	=
--	a/b\\ c 
at	--g

ex	x
--	 
at	--f
op	=
--	a/b\\ c\\ d e
dt	\\ 
--	f

ex	x
--	 a/b\\ c=d\\ e

ex	x
--	 a/b\\ \\ c

ex	x
--	 a/b\\\\\\ c

va	X
op	=
--	a/b\\ c\\ d 
ex	e\\ f

ex	x
--	 a/b
dt	\\

"#,
    ),
    (
        r#"issue 231/paths in parameter words"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a\ b}
echo ${x:-a}b\ c}
echo ${x:-a/b}c\ d}
echo ${x:-a/{b}\ c}
echo ${x:-{a}/b\ c}
echo ${x:-a/b
echo ${x:=a/b\ c}
echo ${x#a/b\ c}
echo ${x:-$(a/b\ c)}
x a/b{c}d\ e
x a/{b}
x a/}
x {a}/b\ c
x }/b\ c
x a}/b\ c
x a}b/c\ d
x a{b}/c\ d
x a{b/c\ d
x {/a\ b
x a{/b\ c"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a
dt	\\ 
--	b
va	}

bu	echo
--	 
va	${x
op	:-
--	a
va	}
--	b
dt	\\ 
--	c}

bu	echo
--	 
va	${x
op	:-
--	a/b
va	}
--	c
dt	\\ 
--	d}

bu	echo
--	 
va	${x
op	:-
--	a/{b
va	}
dt	\\ 
--	c}

bu	echo
--	 
va	${x
op	:-
--	{a
va	}
--	/b\\ c}

bu	echo
--	 
va	${x
op	:-
--	a/b

bu	echo
--	 
va	${x
op	:=
--	a/b\\ c
va	}

bu	echo
--	 
va	${x
op	#
--	a/b\\ c
va	}

bu	echo
--	 
va	${x
op	:-
va	$(
ex	a/b\\ c
va	)}

ex	x
--	 a/b{c}d\\ e

ex	x
--	 a/{b}

ex	x
--	 a/}

ex	x
--	 {a}/b\\ c

ex	x
--	 }/b\\ c

ex	x
--	 a}/b\\ c

ex	x
--	 a}b/c\\ d

ex	x
--	 a{b}/c\\ d

ex	x
--	 a{b/c\\ d

ex	x
--	 {/a\\ b

ex	x
--	 a{/b\\ c

"#,
    ),
    (
        r#"issue 231/plain text after a glob class"#,
        r#"bash"#,
        false,
        r#"x a[b]c\ d
x [b]c\ d
x [b]\ d
x a[b]c d\ e
x a/b[c]d/e\ f
x a/b[c]\ d
x a/[b]c\ d
x a/b[c]$d\ e
x a[b]c/d\ e
x a[b]/c\ d
x [a]/b\ c
x a/b[c][d]e\ f
x a/b[c]d*\ e
x a[b]c*\ d
x a[b]c$d\ e
x a[b]cd\nx
x a[b]c\\d
x a[b]c\ d\ e
x a[b]c"d"\ e
x a[b]c[d]e\ f
x a[^b]c\ d
x a[b-c]d\ e
x a*b\ c
x a?b\ c
x a{b,c}d\ e
x "a"b\ c
x $a\ b
x $a/b\ c
x a$b/c\ d"#,
        r#"ex	x
--	 a
pp	[
ss	b
pp	]
--	c\\ d

ex	x
--	 
pp	[
ss	b
pp	]
--	c\\ d

ex	x
--	 
pp	[
ss	b
pp	]
dt	\\ 
--	d

ex	x
--	 a
pp	[
ss	b
pp	]
--	c d
dt	\\ 
--	e

ex	x
--	 a/b
pp	[
ss	c
pp	]
--	d/e\\ f

ex	x
--	 a/b
pp	[
ss	c
pp	]
dt	\\ 
--	d

ex	x
--	 a/
pp	[
ss	b
pp	]
--	c\\ d

ex	x
--	 a/b
pp	[
ss	c
pp	]
va	$d
dt	\\ 
--	e

ex	x
--	 a
pp	[
ss	b
pp	]
--	c/d\\ e

ex	x
--	 a
pp	[
ss	b
pp	]
--	/c\\ d

ex	x
--	 
pp	[
ss	a
pp	]
--	/b\\ c

ex	x
--	 a/b
pp	[
ss	c
pp	][
ss	d
pp	]
--	e\\ f

ex	x
--	 a/b
pp	[
ss	c
pp	]
--	d
pp	*
dt	\\ 
--	e

ex	x
--	 a
pp	[
ss	b
pp	]
--	c
pp	*
dt	\\ 
--	d

ex	x
--	 a
pp	[
ss	b
pp	]
--	c
va	$d
dt	\\ 
--	e

ex	x
--	 a
pp	[
ss	b
pp	]
--	cd\\nx

ex	x
--	 a
pp	[
ss	b
pp	]
--	c\\\\d

ex	x
--	 a
pp	[
ss	b
pp	]
--	c\\ d\\ e

ex	x
--	 a
pp	[
ss	b
pp	]
--	c
st	"d"
dt	\\ 
--	e

ex	x
--	 a
pp	[
ss	b
pp	]
--	c
pp	[
ss	d
pp	]
--	e\\ f

ex	x
--	 a
pp	[^
ss	b
pp	]
--	c\\ d

ex	x
--	 a
pp	[
ss	b
pp	-
ss	c
pp	]
--	d\\ e

ex	x
--	 a
pp	*
--	b\\ c

ex	x
--	 a
pp	?
--	b\\ c

ex	x
--	 a
dt	{b
op	,
dt	c}
--	d
dt	\\ 
--	e

ex	x
--	 
st	"a"
--	b
dt	\\ 
--	c

ex	x
--	 
va	$a
dt	\\ 
--	b

ex	x
--	 
va	$a
--	/b\\ c

ex	x
--	 a
va	$b
--	/c\\ d

"#,
    ),
];
