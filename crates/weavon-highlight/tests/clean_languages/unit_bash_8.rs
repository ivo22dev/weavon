use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/line ends in parameter expansions and tests 4"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b*c
d
echo ${x:-a/
d
echo ${x#a/b
d
echo ${x/a\/b/c
d"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b
pp	*
--	c

ex	d

bu	echo
--	 
va	${x
op	:-
--	a/

ex	d

bu	echo
--	 
va	${x
op	#
--	a/b

ex	d

bu	echo
--	 
va	${x
op	/
ss	a
dt	\\/
ss	b
op	/
--	c

--	d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 5"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b\
d
case ${x:-a/b
in
echo "${x:-ab
c" d"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b
dt	\\

--	d

cf	case
--	 
va	${x
op	:-
--	a/b

er	in

bu	echo
--	 
st	"
va	${x
op	:-
--	ab

--	c
st	" d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 6"#,
        r#"bash"#,
        false,
        r#"in
[[ -z c ]]
x=${x:-a/b
echo c
x <${x:-a/b
echo c
echo ${x:-a/b}${y:-c/d
echo e
echo ${x:-a/b} ${y:-c*d
echo e
echo `x ${y:-a/b
echo c`
echo ${x:-a/b
echo ${x:-a/b
echo c
echo ${x:-/
d
echo ${x:-a\ b/c
d
echo ${x:-$y/b
d
echo ${x:-"a"/b
d
echo ${x#a*b
d
echo ${x#*
d
echo ${x%a?b
d
echo ${x##*/
d
echo ${x/a/b/c
d
echo ${x/a*b/c
d"#,
        r#"er	in

kw	[[
--	 
ot	-z
--	 c 
kw	]]

va	x
op	=
va	${x
op	:-
--	a/b

bu	echo
--	 c

ex	x
--	 
op	<
va	${x
op	:-
--	a/b

bu	echo
--	 c

bu	echo
--	 
va	${x
op	:-
--	a/b
va	}${y
op	:-
--	c/d

bu	echo
--	 e

bu	echo
--	 
va	${x
op	:-
--	a/b
va	}
--	 
va	${y
op	:-
--	c
pp	*
--	d

bu	echo
--	 e

bu	echo
--	 
kw	`
ex	x
--	 
va	${y
op	:-
--	a/b

bu	echo
--	 c
kw	`

bu	echo
--	 
va	${x
op	:-
--	a/b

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
--	/

ex	d

bu	echo
--	 
va	${x
op	:-
--	a\\ b/c

ex	d

bu	echo
--	 
va	${x
op	:-
va	$y
--	/b

ex	d

bu	echo
--	 
va	${x
op	:-
st	"a"
--	/b

ex	d

bu	echo
--	 
va	${x
op	#
--	a
pp	*
--	b

ex	d

bu	echo
--	 
va	${x
op	#
pp	*

ex	d

bu	echo
--	 
va	${x
op	%
--	a
pp	?
--	b

ex	d

bu	echo
--	 
va	${x
op	##
pp	*
--	/

ex	d

bu	echo
--	 
va	${x
op	/
ss	a
op	/
--	b/c

ex	d

bu	echo
--	 
va	${x
op	/
ss	a
pp	*
ss	b
op	/
--	c

--	d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 7"#,
        r#"bash"#,
        false,
        r#"echo ${x:1/2
d"#,
        r#"bu	echo
--	 
va	${x
op	:
dv	1
--	/
dv	2

--	d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 8"#,
        r#"bash"#,
        false,
        r#"echo ${x[a/b
d"#,
        r#"bu	echo
--	 
va	${x
op	[
--	a/b

--	d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 9"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a/b "q
r" s}
echo ${x:-a/b${y}
c
echo ${x:-a*
c
echo ${x:-*
c
echo ${x:-{a,b}/c
d
echo ${x:-a/b}
c
echo ${x:+a/b
c
echo ${x-a/b
c
echo ${x:=a?
c
echo ${x:-a/b c/d
e
echo ${x:-a/b'c
d'
echo ${x:-a[b]/c
d
echo ${x%/
d
echo ${x/a/
d"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a/b 
st	"q

st	r"
--	 s
va	}

bu	echo
--	 
va	${x
op	:-
--	a/b
va	${y}

ex	c

bu	echo
--	 
va	${x
op	:-
--	a
pp	*

ex	c

bu	echo
--	 
va	${x
op	:-
pp	*

ex	c

bu	echo
--	 
va	${x
op	:-
--	{a,b
va	}
--	/c

ex	d

bu	echo
--	 
va	${x
op	:-
--	a/b
va	}

ex	c

bu	echo
--	 
va	${x
op	:+
--	a/b

ex	c

bu	echo
--	 
va	${x
op	-
--	a/b

ex	c

bu	echo
--	 
va	${x
op	:=
--	a
pp	?

ex	c

bu	echo
--	 
va	${x
op	:-
--	a/b c/d

ex	e

bu	echo
--	 
va	${x
op	:-
--	a/b
st	'c

st	d'

bu	echo
--	 
va	${x
op	:-
--	a[b]/c

ex	d

bu	echo
--	 
va	${x
op	%
--	/

ex	d

bu	echo
--	 
va	${x
op	/
ss	a
op	/

--	d

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 10"#,
        r#"bash"#,
        false,
        r#"echo ${x:-a b/c
d
echo ${x:-a/b c
d
echo ${x:-a*b c
d
echo ${x:-a b
c"#,
        r#"bu	echo
--	 
va	${x
op	:-
--	a b/c

ex	d

bu	echo
--	 
va	${x
op	:-
--	a/b c

ex	d

bu	echo
--	 
va	${x
op	:-
--	a
pp	*
--	b c

ex	d

bu	echo
--	 
va	${x
op	:-
--	a b

--	c

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 11"#,
        r#"bash"#,
        false,
        r#"[ -f x ] y
)
[ -f x ] y
}
[ -f x ] y
fi
[ -f x ] y
done
[ -f x ] y
esac
[ -f x ] y
echo b
[ -f x ] y
-c d
[ -f x ] y
]
[ -f x ] y
]]
[[ x ]] y
)
[[ x ]] y
}
[[ x ]] y
fi
[[ x ]] y
done
[[ x ]] y
esac
[[ x ]] y
echo b
[[ x ]] y
-c d
[[ x ]] y
]
[[ x ]] y
]]
[ x ] y --z
)
[ x ] y --z
}
[ x ] y --z
fi
[ x ] y --z
done
[ x ] y --z
esac
[ x ] y --z
echo b
[ x ] y --z
-c d
[ x ] y --z
]
[ x ] y --z
]]
x a/b\
)
x a/b\
}
x a/b\
fi
x a/b\
done
x a/b\
esac
x a/b\
echo b
x a/b\
]
x a/b\
]]
[ -f x ] --a
)
[ -f x ] --a
}
[ -f x ] --a
fi
[ -f x ] --a
done
[ -f x ] --a
esac
[ -f x ] --a
echo b
[ -f x ] --a
-c d
[ -f x ] --a
]
[ -f x ] --a
]]
echo a
)
echo a
fi
echo a
done
echo a
esac
echo a
echo b
echo a
-c d
echo a
]
echo a
]]
x --a=b\
-c d
x a/b\
c d
x \
  -c d
x a \
  -c d
x a\
 -c d
x a\
b -c
[[ ${x:-ab
-z c ]]"#,
        r#"bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

er	)

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

er	}

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

cf	fi

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

cf	done

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

er	esac

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

bu	echo
--	 b

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

ex	-c
--	 d

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

ex	]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

ex	]]

kw	[[
--	 x 
kw	]]
--	 
ex	y

er	)

kw	[[
--	 x 
kw	]]
--	 
ex	y

er	}

kw	[[
--	 x 
kw	]]
--	 
ex	y

cf	fi

kw	[[
--	 x 
kw	]]
--	 
ex	y

cf	done

kw	[[
--	 x 
kw	]]
--	 
ex	y

er	esac

kw	[[
--	 x 
kw	]]
--	 
ex	y

bu	echo
--	 b

kw	[[
--	 x 
kw	]]
--	 
ex	y

ex	-c
--	 d

kw	[[
--	 x 
kw	]]
--	 
ex	y

ex	]

kw	[[
--	 x 
kw	]]
--	 
ex	y

ex	]]

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

er	)

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

er	}

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

cf	fi

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

cf	done

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

er	esac

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

bu	echo
--	 b

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

ex	-c
--	 d

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

ex	]

bu	[
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

ex	]]

ex	x
--	 a/b
dt	\\

er	)

ex	x
--	 a/b
dt	\\

--	}

ex	x
--	 a/b
dt	\\

--	fi

ex	x
--	 a/b
dt	\\

--	done

ex	x
--	 a/b
dt	\\

--	esac

ex	x
--	 a/b
dt	\\

--	echo b

ex	x
--	 a/b
dt	\\

--	]

ex	x
--	 a/b
dt	\\

--	]]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

er	)

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

er	}

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

cf	fi

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

cf	done

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

er	esac

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

bu	echo
--	 b

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

ex	-c
--	 d

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

ex	]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	--a

ex	]]

bu	echo
--	 a

er	)

bu	echo
--	 a

cf	fi

bu	echo
--	 a

cf	done

bu	echo
--	 a

er	esac

bu	echo
--	 a

bu	echo
--	 b

bu	echo
--	 a

ex	-c
--	 d

bu	echo
--	 a

ex	]

bu	echo
--	 a

ex	]]

ex	x
--	 
at	--a
op	=
--	b
dt	\\

--	-c d

ex	x
--	 a/b
dt	\\

--	c d

ex	x
--	 
dt	\\

--	  
at	-c
--	 d

ex	x
--	 a 
dt	\\

--	  
at	-c
--	 d

ex	x
--	 a
dt	\\

--	 
at	-c
--	 d

ex	x
--	 a
dt	\\

--	b 
at	-c

kw	[[
--	 
va	${x
op	:-
--	ab

--	-z c ]]

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 12"#,
        r#"bash"#,
        false,
        r#"echo ${x^^a/b
c"#,
        r#"bu	echo
--	 
va	${x
op	^^
ss	a/b

ss	c

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 13"#,
        r#"bash"#,
        false,
        r#"echo ${x^^a*
c"#,
        r#"bu	echo
--	 
va	${x
op	^^
ss	a
pp	*

ss	c

"#,
    ),
    (
        r#"bash/line ends in parameter expansions and tests 14"#,
        r#"bash"#,
        false,
        r#"echo ${x^^a
c}"#,
        r#"bu	echo
--	 
va	${x
op	^^
ss	a

ss	c
va	}

"#,
    ),
];
