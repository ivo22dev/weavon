use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/line continuations 73"#,
        r#"bash"#,
        false,
        r#"case a{b,c} in x) y;; esac\"#,
        r#"cf	case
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 74"#,
        r#"bash"#,
        false,
        r#"case `x` in x) y;; esac\"#,
        r#"cf	case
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 75"#,
        r#"bash"#,
        false,
        r#"case a <b in x) y;; esac\"#,
        r#"cf	case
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 76"#,
        r#"bash"#,
        false,
        r#"case {1..2} in x) y;; esac\"#,
        r#"cf	case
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 77"#,
        r#"bash"#,
        false,
        r#"x <&- y\"#,
        r#"ex	x
--	 
op	<&
--	- y
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 78"#,
        r#"bash"#,
        false,
        r#"local\ x y\"#,
        r#"bu	local
dt	\\ 
--	x y
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 79"#,
        r#"bash"#,
        false,
        r#"read a\ b c\"#,
        r#"bu	read
--	 
va	a
dt	\\ 
--	b 
va	c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 80"#,
        r#"bash"#,
        false,
        r#"[\ x ]\"#,
        r#"ex	[\\ x
--	 ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 81"#,
        r#"bash"#,
        false,
        r#"case x in a\|b) y;; esac\"#,
        r#"cf	case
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 82"#,
        r#"bash"#,
        false,
        r#"echo ${x//a\ b/c}\"#,
        r#"bu	echo
--	 
va	${x
op	//
ss	a
dt	\\ 
ss	b
op	/
--	c
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 83"#,
        r#"bash"#,
        false,
        r#"x >a[b c\ d\"#,
        r#"ex	x
--	 
op	>
--	a[b c
dt	\\ 
--	d
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 84"#,
        r#"bash"#,
        false,
        r#"done > f x\"#,
        r#"cf	done
--	 
op	>
--	 f 
ex	x
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 85"#,
        r#"bash"#,
        false,
        r#"done)\"#,
        r#"cf	done
er	)
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 86"#,
        r#"bash"#,
        false,
        r#"read a$b c\"#,
        r#"bu	read
--	 
va	a$b
--	 
va	c
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 87"#,
        r#"bash"#,
        false,
        r#"local -a x=(1 2)\"#,
        r#"bu	local
--	 
at	-a
--	 
va	x
op	=
va	(
--	1 2
va	)
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 88"#,
        r#"bash"#,
        false,
        r#"[ x y z ]\"#,
        r#"bu	[
--	 x y z 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 89"#,
        r#"bash"#,
        false,
        r#"[ -f x y ]\"#,
        r#"bu	[
--	 
ot	-f
--	 x 
er	y
--	 
ex	]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 90"#,
        r#"bash"#,
        false,
        r#"[ -f x -o -d y ]\"#,
        r#"bu	[
--	 
ot	-f
--	 x 
ot	-o
--	 
ot	-d
--	 y 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 91"#,
        r#"bash"#,
        false,
        r#"[ x = y -o z = w ]\"#,
        r#"bu	[
--	 x 
ot	=
--	 y 
ot	-o
--	 z 
ot	=
--	 w 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 92"#,
        r#"bash"#,
        false,
        r#"[ ! x = y ]\"#,
        r#"bu	[
--	 
ot	!
--	 x 
ot	=
--	 y 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 93"#,
        r#"bash"#,
        false,
        r#"[ x ! y ]\"#,
        r#"bu	[
--	 x ! y 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 94"#,
        r#"bash"#,
        false,
        r#"[ -f -a ]\"#,
        r#"bu	[
--	 
ot	-f
--	 -a 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 95"#,
        r#"bash"#,
        false,
        r#"[ "$a" != "$b" -o -n "$c" ]\"#,
        r#"bu	[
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
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 96"#,
        r#"bash"#,
        false,
        r#"[[ x == y -a -f z ]]\"#,
        r#"kw	[[
--	 x 
ot	==
--	 y 
er	-a
--	 
ex	-f
--	 z ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 97"#,
        r#"bash"#,
        false,
        r#"[[ ( x ) ]]\"#,
        r#"kw	[[
--	 
op	(
--	 x 
op	)
--	 ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 98"#,
        r#"bash"#,
        false,
        r#"[[ x = y z ]]\"#,
        r#"kw	[[
--	 x 
ot	=
--	 y 
er	z
--	 
ex	]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 99"#,
        r#"bash"#,
        false,
        r#"[ -f x ] && [ -d y ]\"#,
        r#"bu	[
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
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 100"#,
        r#"bash"#,
        false,
        r#"[ -z "${x:-}" ]\"#,
        r#"bu	[
--	 
ot	-z
--	 
st	"
va	${x
op	:-
va	}
st	"
--	 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 101"#,
        r#"bash"#,
        false,
        r#"[ x -nt y z ] w\"#,
        r#"bu	[
--	 x 
ot	-nt
--	 y 
er	z
--	 
ex	]
--	 w
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 102"#,
        r#"bash"#,
        false,
        r#"[ -f ]\"#,
        r#"bu	[
--	 
ot	-f
--	 ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 103"#,
        r#"bash"#,
        false,
        r#"[ ]\"#,
        r#"bu	[
--	 ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 104"#,
        r#"bash"#,
        false,
        r#"[ x >y ]\"#,
        r#"bu	[
--	 x 
er	>
--	y ]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 105"#,
        r#"bash"#,
        false,
        r#"[[ x =~ a ]] && y\"#,
        r#"kw	[[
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 106"#,
        r#"bash"#,
        false,
        r#"[ x = y ] && z\"#,
        r#"bu	[
--	 x 
ot	=
--	 y 
bu	]
--	 
kw	&&
--	 
ex	z
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 107"#,
        r#"bash"#,
        false,
        r#"[ $(x) = y ]\"#,
        r#"bu	[
--	 
va	$(
ex	x
va	)
--	 
ot	=
--	 y 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 108"#,
        r#"bash"#,
        false,
        r#"[ x = y]\"#,
        r#"bu	[
--	 x 
ot	=
--	 y]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 109"#,
        r#"bash"#,
        false,
        r#"[[ -f x]] y\"#,
        r#"kw	[[
--	 
ot	-f
--	 x]] y
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 110"#,
        r#"bash"#,
        false,
        r#"[[ x -eq 1 || y -lt 2 ]]\"#,
        r#"kw	[[
--	 x 
ot	-eq
--	 1 
kw	||
--	 y 
ot	-lt
--	 2 
er	]]\\

"#,
    ),
    (
        r#"bash/line continuations 111"#,
        r#"bash"#,
        false,
        r#"[[ ( x ) y ]]\"#,
        r#"kw	[[
--	 
op	(
--	 x 
op	)
--	 y ]]
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 112"#,
        r#"bash"#,
        false,
        r#"[ ! -f x -a ! -d y ]\"#,
        r#"bu	[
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
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 113"#,
        r#"bash"#,
        false,
        r#"[ -f x -a y = z ]\"#,
        r#"bu	[
--	 
ot	-f
--	 x 
ot	-a
--	 y 
ot	=
--	 z 
er	]\\

"#,
    ),
    (
        r#"bash/line continuations 114"#,
        r#"bash"#,
        false,
        r#"[[ -n $x ]] && y\"#,
        r#"kw	[[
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 115"#,
        r#"bash"#,
        false,
        r#"x > "${a[1]}/b"\"#,
        r#"ex	x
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 116"#,
        r#"bash"#,
        false,
        r#"echo ${a[1]}\"#,
        r#"bu	echo
--	 
va	${a
op	[
dv	1
op	]
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 117"#,
        r#"bash"#,
        false,
        r#"echo ${a[$i]}\"#,
        r#"bu	echo
--	 
va	${a
op	[
va	$i
op	]
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 118"#,
        r#"bash"#,
        false,
        r#"echo ${#a[1]}\"#,
        r#"bu	echo
--	 
va	${
op	#
va	a
op	[
dv	1
op	]
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 119"#,
        r#"bash"#,
        false,
        r#"x > *\"#,
        r#"ex	x
--	 
op	>
--	 
pp	*
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 120"#,
        r#"bash"#,
        false,
        r#"x >{a,b} y\"#,
        r#"ex	x
--	 
op	>
dt	{a
op	,
dt	b}
--	 y
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 121"#,
        r#"bash"#,
        false,
        r#"echo ${x[1]@Q}\"#,
        r#"bu	echo
--	 
va	${x
op	[
dv	1
op	]@
va	Q}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 122"#,
        r#"bash"#,
        false,
        r#"echo ${x.y}\"#,
        r#"bu	echo
--	 
va	${x
er	.y
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 123"#,
        r#"bash"#,
        false,
        r#"echo ${x[1]:2}\"#,
        r#"bu	echo
--	 
va	${x
op	[
dv	1
op	]:
dv	2
va	}
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 124"#,
        r#"bash"#,
        false,
        r#"echo ${#x} ${#x[@]} ${x[@]} ${x[*]} ${!x} ${!x[@]}\"#,
        r#"bu	echo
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 125"#,
        r#"bash"#,
        false,
        r#"echo ${1} ${10} ${@} ${*} ${#} ${?} ${$} ${!} ${-} ${_}\"#,
        r#"bu	echo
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
dt	\\

"#,
    ),
    (
        r#"bash/line continuations 126"#,
        r#"bash"#,
        false,
        r#"echo ${}\"#,
        r#"bu	echo
--	 
va	${}
dt	\\

"#,
    ),
    (
        r#"bash/case modification and search patterns 1"#,
        r#"bash"#,
        false,
        r#"echo ${x^^a*b}
echo ${x,,[ab]}
echo ${x^a?}
echo ${x,$y}
echo ${x^^a\ b}
echo ${x^^a/b}
echo ${x^^}
echo ${x^^a}b
echo ${x^^a b}
echo ${x^^a\"#,
        r#"bu	echo
--	 
va	${x
op	^^
ss	a
pp	*
ss	b
va	}

bu	echo
--	 
va	${x
op	,,
ss	[ab]
va	}

bu	echo
--	 
va	${x
op	^
ss	a
pp	?
va	}

bu	echo
--	 
va	${x
op	,
va	$y}

bu	echo
--	 
va	${x
op	^^
ss	a
dt	\\ 
ss	b
va	}

bu	echo
--	 
va	${x
op	^^
ss	a/b
va	}

bu	echo
--	 
va	${x
op	^^
va	}

bu	echo
--	 
va	${x
op	^^
ss	a
va	}
--	b

bu	echo
--	 
va	${x
op	^^
ss	a b
va	}

bu	echo
--	 
va	${x
op	^^
ss	a
dt	\\

"#,
    ),
    (
        r#"bash/case modification and search patterns 2"#,
        r#"bash"#,
        false,
        r#"echo ${x\"#,
        r#"bu	echo
--	 
va	${x
er	\\

"#,
    ),
    (
        r#"bash/case modification and search patterns 3"#,
        r#"bash"#,
        false,
        r#"echo ${x:\"#,
        r#"bu	echo
--	 
va	${x
op	:
dt	\\

"#,
    ),
    (
        r#"bash/case modification and search patterns 4"#,
        r#"bash"#,
        false,
        r#"echo ${x#\"#,
        r#"bu	echo
--	 
va	${x
op	#
dt	\\

"#,
    ),
    (
        r#"bash/case modification and search patterns 5"#,
        r#"bash"#,
        false,
        r#"echo ${x/$y/c}
echo ${x/a$y/c}
echo ${x,a$y}
echo ${x,${y}}
echo ${x^"a"}
echo ${x/"a"/c}
echo ${x^^$(y)}
echo ${x,,a}}
echo ${x^^a{b,c}}"#,
        r#"bu	echo
--	 
va	${x
op	/
va	$y
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	/
ss	a
va	$y
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	,
ss	a
va	$y}

bu	echo
--	 
va	${x
op	,
va	${y}}

bu	echo
--	 
va	${x
op	^
st	"a"
va	}

bu	echo
--	 
va	${x
op	/
st	"a"
op	/
--	c
va	}

bu	echo
--	 
va	${x
op	^^
va	$(
ex	y
va	)}

bu	echo
--	 
va	${x
op	,,
ss	a
va	}
--	}

bu	echo
--	 
va	${x
op	^^
ss	a{b,c
va	}
--	}

"#,
    ),
    (
        r#"bash/words after esac"#,
        r#"bash"#,
        false,
        r#"case x in y) z;; esac\ a
case x in y) z;; esac\
case x in y) z; esac\
case x in y) z; esac\ b
case x in y) z;; esac
case x in y) z;; esac x
case x in y) z;; esac -a
case x in y) z;; esac; x
case x in y) z;; esac | x
case x in y) z;; esac > f
case x in y) z;; esac && x -a
case x in y) z;; esac echo
case x in y) z;; esac x y
case x in y) z;; esac )
case x in y) z;; esac }
case x in y) z;; esac fi
case x in y) z;; esac $x
case x in y) z; esac x
case x in y) z; esac -a
case x in y) z; esac; x
case x in y) z; esac | x
case x in y) z; esac > f
case x in y) z; esac && x -a
case x in y) z; esac echo
case x in y) z; esac x y
case x in y) z; esac )
case x in y) z; esac }
case x in y) z; esac fi
case x in y) z; esac $x"#,
        r#"cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
ex	\\ a

cf	case
--	 x 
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

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
dt	\\

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
ex	\\ b

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
ex	-a

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
kw	;
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
kw	|
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
op	>
--	 f

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
kw	&&
--	 
ex	x
--	 
at	-a

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
bu	echo

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
ex	x
--	 y

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
er	)

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
er	}

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
cf	fi

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
cf	;;
--	 
cf	esac
--	 
va	$x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
ex	-a

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
kw	;
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
kw	|
--	 
ex	x

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
op	>
--	 f

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
kw	&&
--	 
ex	x
--	 
at	-a

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
bu	echo

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
ex	x
--	 y

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
er	)

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
er	}

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
cf	fi

cf	case
--	 x 
kw	in
--	 
ss	y
kw	)
--	 
ex	z
kw	;
--	 
cf	esac
--	 
va	$x

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 1"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a
echo b}
echo ${x:-a b
echo c}
echo ${x
echo}
echo ${x:-a/b
echo c
echo ${x:-ab
echo c"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a

--	echo b
va	}

bu	echo
--	 
va	${x
op	:-
--	a b

--	echo c
va	}

bu	echo
--	 
va	${x

er	echo
va	}

bu	echo
--	 
va	${x
op	:-
--	a/b

bu	echo
--	 c

bu	echo
--	 
va	${x
op	:-
--	ab

--	echo c

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 2"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a\ b
echo c"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a
dt	\\ 
--	b

--	echo c

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 3"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a*b
echo c
echo ${x:-"a
b"}
echo ${x:-a/b c
echo d
echo ${x:-a/b
}
x a/b
echo
x a*b
echo
}
echo a
}
(echo ${x:-a/b
echo c)
x $(echo ${x:-a/b
echo c)
echo ${x:-a/b
echo ${y}
echo ${x:-a/b
-c d
echo ${x:-a/b
)
echo ${x:-a/b
fi
if x; then echo ${x:-a/b
fi
echo ${x:-a?b
c
echo ${x:-a[b]c
d"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a
pp	*
--	b

bu	echo
--	 c

bu	echo
--	 
va	${x
op	:-
st	"a

st	b"
va	}

bu	echo
--	 
va	${x
op	:-
--	a/b c

bu	echo
--	 d

bu	echo
--	 
va	${x
op	:-
--	a/b

er	}

ex	x
--	 a/b

bu	echo

ex	x
--	 a
pp	*
--	b

bu	echo

er	}

bu	echo
--	 a

er	}

kw	(
bu	echo
--	 
va	${x
op	:-
--	a/b

bu	echo
--	 c
kw	)

ex	x
--	 
va	$(
bu	echo
--	 
va	${x
op	:-
--	a/b

bu	echo
--	 c
va	)

bu	echo
--	 
va	${x
op	:-
--	a/b

bu	echo
--	 
va	${y}

bu	echo
--	 
va	${x
op	:-
--	a/b

ex	-c
--	 d

bu	echo
--	 
va	${x
op	:-
--	a/b

er	)

bu	echo
--	 
va	${x
op	:-
--	a/b

cf	fi

cf	if
--	 
ex	x
kw	;
--	 
cf	then
--	 
bu	echo
--	 
va	${x
op	:-
--	a/b

cf	fi

bu	echo
--	 
va	${x
op	:-
--	a
pp	?
--	b

ex	c

bu	echo
--	 
va	${x
op	:-
--	a[b]c

--	d

"#,
    ),
];
