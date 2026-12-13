use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/transitions of test expressions 4"#,
        r#"bash"#,
        false,
        r#"[ x]"#,
        r#"bu	[
--	 x]

"#,
    ),
    (
        r#"bash/transitions of test expressions 5"#,
        r#"bash"#,
        false,
        r#"[ -f x] y
[[ -f x]] y"#,
        r#"bu	[
--	 
ot	-f
--	 x] 
er	y

kw	[[
--	 
ot	-f
--	 x]] y

"#,
    ),
    (
        r#"bash/transitions of test expressions 6"#,
        r#"bash"#,
        false,
        r#"[[ x == y ]]
[[ x != y ]]
[[ x -eq 1 || y -lt 2 ]]
[[ ( x == y ) ]]
[[ ! ( x ) ]]
[[ ( ! x ) ]]
[[ ( x ) y ]]
[[ x ( y ) ]]
[[ -f ( ]]"#,
        r#"kw	[[
--	 x 
ot	==
--	 y 
kw	]]

kw	[[
--	 x 
ot	!=
--	 y 
kw	]]

kw	[[
--	 x 
ot	-eq
--	 1 
kw	||
--	 y 
ot	-lt
--	 2 
kw	]]

kw	[[
--	 
op	(
--	 x 
ot	==
--	 y 
op	)
--	 
kw	]]

kw	[[
--	 
ot	!
--	 
op	(
--	 x 
op	)
--	 
kw	]]

kw	[[
--	 
op	(
--	 ! x 
op	)
--	 
kw	]]

kw	[[
--	 
op	(
--	 x 
op	)
--	 y 
kw	]]

kw	[[
--	 x 
op	(
--	 y 
op	)
--	 
kw	]]

kw	[[
--	 
ot	-f
--	 
op	(
--	 
kw	]]

"#,
    ),
    (
        r#"bash/transitions of test expressions 7"#,
        r#"bash"#,
        false,
        r#"[ ( x ) ]
[ ! -f x -a ! -d y ]
[ ! x -a y ]
[[ ! x && ! y ]]
[ -f x -a y = z ]
[ -f x -a ]
[ -f x -o ! -d y ]
[[ -n $x ]] && y
[ -n "$x" ] && [ -z "$y" ]
if [ -f x ]; then y; fi
while [ $i -lt 3 ]; do i=1; done
[ -f x ] || [ -d y ] && z
test -f x && y"#,
        r#"bu	[
--	 
er	(
--	 x 
er	)
--	 
bu	]

bu	[
--	 
ot	!
--	 
ot	-f
--	 x 
ot	-a
--	 
ot	!
--	 
ot	-d
--	 y 
bu	]

bu	[
--	 
ot	!
--	 x -a y 
bu	]

kw	[[
--	 
ot	!
--	 x 
kw	&&
--	 
ot	!
--	 y 
kw	]]

bu	[
--	 
ot	-f
--	 x 
ot	-a
--	 y 
ot	=
--	 z 
bu	]

bu	[
--	 
ot	-f
--	 x 
ot	-a
--	 
bu	]

bu	[
--	 
ot	-f
--	 x 
ot	-o
--	 
ot	!
--	 
ot	-d
--	 y 
bu	]

kw	[[
--	 
ot	-n
--	 
va	$x
--	 
kw	]]
--	 
kw	&&
--	 
ex	y

bu	[
--	 
ot	-n
--	 
st	"
va	$x
st	"
--	 
bu	]
--	 
kw	&&
--	 
bu	[
--	 
ot	-z
--	 
st	"
va	$y
st	"
--	 
bu	]

cf	if
--	 
bu	[
--	 
ot	-f
--	 x 
bu	]
kw	;
--	 
cf	then
--	 
ex	y
kw	;
--	 
cf	fi

cf	while
--	 
bu	[
--	 
va	$i
--	 
ot	-lt
--	 3 
bu	]
kw	;
--	 
cf	do
--	 
va	i
op	=
--	1
kw	;
--	 
cf	done

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
kw	||
--	 
bu	[
--	 
ot	-d
--	 y 
bu	]
--	 
kw	&&
--	 
ex	z

bu	test
--	 
at	-f
--	 x 
kw	&&
--	 
ex	y

"#,
    ),
    (
        r#"bash/command words with escapes"#,
        r#"bash"#,
        false,
        r#"a\ b x
\ a x
a\ x
\a x
a\$b x
a\"b x
a*b x
*b x
a?b x
a[b] x
[b]c x
a{b,c} x
a/b x
a/b\ c x
a\ b/c x
cp\ x y
echo\ x y
if\ x y
a\ b\ c x
a\ b=c x
a\=b c
a=b\ c d
a\\ x
a\ b; c\ d
x | a\ b c
>#a x
x >#a
a\ b"c" x
a\ b$c x
a\ b'c' x
a\ b--c x
a\ b# x
a\ b] x
a\ b} x
a\ b{ x
a\ b( x
a\ b() x
a\ b=( x"#,
        r#"ex	a\\ b
--	 x

ex	\\ a
--	 x

ex	a\\ x

ex	\\a
--	 x

ex	a\\$b
--	 x

ex	a\\"b
--	 x

ex	a*b
--	 x

ex	*b
--	 x

ex	a?b
--	 x

va	a
op	[
--	b
op	]
--	 
ex	x

ex	[b]c
--	 x

ex	a
dt	{b
op	,
dt	c}
--	 x

ex	a/b
--	 x

ex	a/b\\ c
--	 x

ex	a\\ b/c
--	 x

fu	cp
dt	\\ 
--	x y

bu	echo
dt	\\ 
--	x y

cf	if
ex	\\ x
--	 y

ex	a\\ b\\ c
--	 x

ex	a\\ b=c
--	 x

ex	a\\=b
--	 c

va	a
op	=
--	b
dt	\\ 
--	c 
ex	d

ex	a\\\\
--	 x

ex	a\\ b
kw	;
--	 
ex	c\\ d

ex	x
--	 
kw	|
--	 
ex	a\\ b
--	 c

op	>
co	#a x

ex	x
--	 
op	>
co	#a

ex	a\\ b
st	"c"
--	 x

ex	a\\ b
va	$c
--	 x

ex	a\\ b
st	'c'
--	 x

ex	a\\ b--c
--	 x

ex	a\\ b#
--	 x

ex	a\\ b]
--	 x

ex	a\\ b}
--	 x

ex	a\\ b{
--	 x

ex	a\\ b
er	(
--	 
ex	x

ex	a\\ b
er	(
kw	)
--	 
ex	x

ex	a\\ b=
er	(
--	 
ex	x

"#,
    ),
    (
        r#"bash/keywords before an escape"#,
        r#"bash"#,
        false,
        r#"ab$c x
a$b x
a\ b$c x
\cp x
\ls x
\echo x
[\ x ]
{\ x; }
.\ x
:\ x
for f in\ x; do y; done
fi\ x
done\ x
esac\ x
local\ x
read\ x
case\ x in y) z;; esac
function\ x
then\ x
x >& a\ b c\ d
x >&a\ b
x >&-
x 2>&1-
x >&$a\ b
x 2>&1 --a
case a*b\ c in x) y;; esac
case a\ b in x) y;; esac
case $a/b\ c in x) y;; esac
x a*#b c
x a*-b c
a[b] x
a[b]=c x
a[b]\ c x
X=a/b\ c\ d e\ f"#,
        r#"ex	ab
va	$c
--	 x

ex	a
va	$b
--	 x

ex	a\\ b
va	$c
--	 x

ex	\\cp
--	 x

ex	\\ls
--	 x

ex	\\echo
--	 x

ex	[\\ x
--	 ]

ex	{\\ x
kw	;
--	 
er	}

bu	.
dt	\\ 
--	x

bu	:
dt	\\ 
--	x

cf	for
--	 f 
kw	in
dt	\\ 
--	x
kw	;
--	 
cf	do
--	 
ex	y
kw	;
--	 
cf	done

cf	fi
ex	\\ x

cf	done
ex	\\ x

er	esac
ex	\\ x

bu	local
dt	\\ 
--	x

bu	read
dt	\\ 
--	x

cf	case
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

kw	function
ex	\\ x

cf	then
ex	\\ x

ex	x
--	 
op	>&
--	 a\\ b c
dt	\\ 
--	d

ex	x
--	 
op	>&
--	a\\ b

ex	x
--	 
op	>&
--	-

ex	x
--	 
dv	2
op	>&
dv	1
kw	-

ex	x
--	 
op	>&
va	$a
dt	\\ 
--	b

ex	x
--	 
dv	2
op	>&
dv	1
--	 
at	--a

cf	case
--	 a*b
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

cf	case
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

cf	case
--	 
va	$a
--	/b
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
--	 a
pp	*
--	#b c

ex	x
--	 a
pp	*
--	-b c

va	a
op	[
--	b
op	]
--	 
ex	x

va	a
op	[
--	b
op	]=
--	c 
ex	x

va	a
op	[
--	b
op	]
ex	\\ c
--	 x

va	X
op	=
--	a/b\\ c\\ d 
ex	e\\ f

"#,
    ),
    (
        r#"bash/case words and file descriptors"#,
        r#"bash"#,
        false,
        r#"case --a in x) y;; esac
case a{b,c} in x) y;; esac
case [a] in x) y;; esac
case a#b in x) y;; esac
case `x` in x) y;; esac
case "$x" in x) y;; esac
case $x/a*b?c\ d in x) y;; esac
case a <b in x) y;; esac
case a b in x) y;; esac
case a ; in x) y;; esac
case {1..2} in x) y;; esac
case ~/a\ b in x) y;; esac
case $(a/b\ c) in x) y;; esac
x 2>&1-x
x 2>&1 -
x 2>&10- y
x <&- y
x 2>&- --a"#,
        r#"cf	case
--	 --a 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 a{b,c} 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 [a] 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 a#b 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 
kw	`
ex	x
kw	`
--	 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 
st	"
va	$x
st	"
--	 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 
va	$x
--	/a*b?c
dt	\\ 
--	d 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 a <b 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 a b 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 a ; 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 {1..2} 
kw	in
--	 
ss	x
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 ~/a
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

cf	case
--	 
va	$(
ex	a/b\\ c
va	)
--	 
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
dv	2
op	>&
--	1-x

ex	x
--	 
dv	2
op	>&
dv	1
--	 
at	-

ex	x
--	 
dv	2
op	>&
dv	10
kw	-
--	 y

ex	x
--	 
op	<&
--	- y

ex	x
--	 
dv	2
op	>&
--	- 
at	--a

"#,
    ),
    (
        r#"bash/a dollar sign as a command"#,
        r#"bash"#,
        false,
        r#"$ cargo login
$ python -m pip install requests
$ x
a $ b
$
$$ x"#,
        r#"ex	$
--	 cargo login

ex	$
--	 python 
at	-m
--	 pip install requests

ex	$
--	 x

ex	a
--	 $ b

ex	$

va	$$
--	 x

"#,
    ),
    (
        r#"bash/keywords, declarations and case patterns"#,
        r#"bash"#,
        false,
        r#"fi x
fi --a
done x y
esac x
fi\ x y
fi\x y
done\ x --y
local\ x y
local a\ b c
read\ x y
read a\ b c
local\ x=1 y
[; x
[\ x ]
case x in a\)b) y;; esac
case x in a\ b) y;; esac
case x in a\|b) y;; esac
case x in \*) y;; esac
echo ${x/a\/b/c}
echo ${x//a\ b/c}
echo ${x/a\}b/c}
x >[a\ b
x >a[b c\ d
x a/[--x y]
x a/[b c\ d"#,
        r#"cf	fi
--	 
ex	x

cf	fi
--	 
ex	--a

cf	done
--	 
ex	x
--	 y

er	esac
--	 
ex	x

cf	fi
ex	\\ x
--	 y

cf	fi
ex	\\x
--	 y

cf	done
ex	\\ x
--	 
at	--y

bu	local
dt	\\ 
--	x y

bu	local
--	 
va	a
dt	\\ 
--	b 
va	c

bu	read
dt	\\ 
--	x y

bu	read
--	 
va	a
dt	\\ 
--	b 
va	c

bu	local
dt	\\ 
--	x=1 y

ex	[
kw	;
--	 
ex	x

ex	[\\ x
--	 ]

cf	case
--	 x 
kw	in
--	 
ss	a
dt	\\)
ss	b
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 x 
kw	in
--	 
ss	a
dt	\\ 
ss	b
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 x 
kw	in
--	 
ss	a
dt	\\|
ss	b
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

cf	case
--	 x 
kw	in
--	 
dt	\\*
kw	)
--	 
ex	y
cf	;;
--	 
cf	esac

bu	echo
--	 
va	${x
op	/
ss	a
dt	\\/
ss	b
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	//
ss	a
dt	\\ 
ss	b
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
ss	a
dt	\\}
ss	b
op	/
--	c
va	}

ex	x
--	 
op	>
--	[a
dt	\\ 
--	b

ex	x
--	 
op	>
--	a[b c
dt	\\ 
--	d

ex	x
--	 a/[--x y]

ex	x
--	 a/[b c
dt	\\ 
--	d

"#,
    ),
    (
        r#"bash/words after keywords and declarations"#,
        r#"bash"#,
        false,
        r#"done < f
done < f x
done > f x
fi 2>&1
done | sort
done; x
done)
esac; x
local a-b c
local a.b c
read a$b c
local a"b" c
read -r a b
local -a x=(1 2)
export A B=1
declare -A m"#,
        r#"cf	done
--	 
op	<
--	 f

cf	done
--	 
op	<
--	 f 
ex	x

cf	done
--	 
op	>
--	 f 
ex	x

cf	fi
--	 
dv	2
op	>&
dv	1

cf	done
--	 
kw	|
--	 
fu	sort

cf	done
kw	;
--	 
ex	x

cf	done
er	)

er	esac
kw	;
--	 
ex	x

bu	local
--	 
va	a
--	-b 
va	c

bu	local
--	 
va	a
--	.b 
va	c

bu	read
--	 
va	a$b
--	 
va	c

bu	local
--	 
va	a
st	"b"
--	 
va	c

bu	read
--	 
at	-r
--	 
va	a
--	 
va	b

bu	local
--	 
at	-a
--	 
va	x
op	=
va	(
--	1 2
va	)

bu	export
--	 
va	A
--	 
va	B
op	=
--	1

bu	declare
--	 
at	-A
--	 
va	m

"#,
    ),
];
