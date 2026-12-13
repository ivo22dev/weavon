use super::Case;

pub(super) const CASES: &[Case] = &[
    (
        r#"bash/options and the end of a test expression"#,
        r#"bash"#,
        false,
        r#"[ --opt ]
[ --opt N ]
[[ --opt ]]
[[ -opt N ]]
[[ -f --g ]]
[[ a\ b ]]
[ a\ b ]
[ -f x ] y
[ -f x ] y --z
[ -f x ] && y --z
[ -f x ]; y --z
[[ x ]] y --z
[[ x ]] "y" --z
[ x ] "y" --z
[ x ] $y --z
[ x ] 1
test -f x --a
test -f x ] --a
x; [ -f x ] --a
[ x ] -a
[[ x ]] -a
[[ x ]]	--a
[ x ]  --a b --c
[ x ] a\ b
[[ x == --a ]]
[[ x =~ --a ]]
[[ $x ]] --a"#,
        r#"bu	[
--	 --opt 
bu	]

bu	[
--	 --opt N 
bu	]

kw	[[
--	 --opt 
kw	]]

kw	[[
--	 -opt N 
kw	]]

kw	[[
--	 
ot	-f
--	 --g 
kw	]]

kw	[[
--	 a
dt	\\ 
--	b 
kw	]]

bu	[
--	 a
dt	\\ 
--	b 
bu	]

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y

bu	[
--	 
ot	-f
--	 x 
bu	]
--	 
ex	y
--	 
at	--z

bu	[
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

bu	[
--	 
ot	-f
--	 x 
bu	]
kw	;
--	 
ex	y
--	 
at	--z

kw	[[
--	 x 
kw	]]
--	 
ex	y
--	 
at	--z

kw	[[
--	 x 
kw	]]
--	 
st	"y"
--	 
at	--z

bu	[
--	 x 
bu	]
--	 
st	"y"
--	 
at	--z

bu	[
--	 x 
bu	]
--	 
va	$y
--	 
at	--z

bu	[
--	 x 
bu	]
--	 
ex	1

bu	test
--	 
at	-f
--	 x 
at	--a

bu	test
--	 
at	-f
--	 x ] 
at	--a

ex	x
kw	;
--	 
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
ex	-a

kw	[[
--	 x 
kw	]]
--	 
ex	-a

kw	[[
--	 x 
kw	]]
--	\t
ex	--a

bu	[
--	 x 
bu	]
--	  
ex	--a
--	 b 
at	--c

bu	[
--	 x 
bu	]
--	 
ex	a\\ b

kw	[[
--	 x 
ot	==
--	 --a 
kw	]]

kw	[[
--	 x 
ot	=~
--	 
ss	--a
--	 
kw	]]

kw	[[
--	 
va	$x
--	 
kw	]]
--	 
ex	--a

"#,
    ),
    (
        r#"bash/binary operators of test expressions"#,
        r#"bash"#,
        false,
        r#"[ x -a y ]
[[ x -a y ]]
[ x -b y ]
[[ x -b y ]]
[ x -c y ]
[[ x -c y ]]
[ x -d y ]
[[ x -d y ]]
[ x -e y ]
[[ x -e y ]]
[ x -f y ]
[[ x -f y ]]
[ x -g y ]
[[ x -g y ]]
[ x -h y ]
[[ x -h y ]]
[ x -i y ]
[[ x -i y ]]
[ x -j y ]
[[ x -j y ]]
[ x -k y ]
[[ x -k y ]]
[ x -l y ]
[[ x -l y ]]
[ x -m y ]
[[ x -m y ]]
[ x -n y ]
[[ x -n y ]]
[ x -o y ]
[[ x -o y ]]
[ x -p y ]
[[ x -p y ]]
[ x -q y ]
[[ x -q y ]]
[ x -r y ]
[[ x -r y ]]
[ x -s y ]
[[ x -s y ]]
[ x -t y ]
[[ x -t y ]]
[ x -u y ]
[[ x -u y ]]
[ x -v y ]
[[ x -v y ]]
[ x -w y ]
[[ x -w y ]]
[ x -x y ]
[[ x -x y ]]
[ x -y y ]
[[ x -y y ]]
[ x -z y ]
[[ x -z y ]]
[ x -A y ]
[[ x -A y ]]
[ x -B y ]
[[ x -B y ]]
[ x -C y ]
[[ x -C y ]]
[ x -D y ]
[[ x -D y ]]
[ x -E y ]
[[ x -E y ]]
[ x -F y ]
[[ x -F y ]]
[ x -G y ]
[[ x -G y ]]
[ x -H y ]
[[ x -H y ]]
[ x -I y ]
[[ x -I y ]]
[ x -J y ]
[[ x -J y ]]
[ x -K y ]
[[ x -K y ]]
[ x -L y ]
[[ x -L y ]]
[ x -M y ]
[[ x -M y ]]
[ x -N y ]
[[ x -N y ]]
[ x -O y ]
[[ x -O y ]]
[ x -P y ]
[[ x -P y ]]
[ x -Q y ]
[[ x -Q y ]]
[ x -R y ]
[[ x -R y ]]
[ x -S y ]
[[ x -S y ]]
[ x -T y ]
[[ x -T y ]]
[ x -U y ]
[[ x -U y ]]
[ x -V y ]
[[ x -V y ]]
[ x -W y ]
[[ x -W y ]]
[ x -X y ]
[[ x -X y ]]
[ x -Y y ]
[[ x -Y y ]]
[ x -Z y ]
[[ x -Z y ]]
[ x -nt y ]
[[ x -nt y ]]
[ x -ot y ]
[[ x -ot y ]]
[ x -ef y ]
[[ x -ef y ]]
[ x -eq y ]
[[ x -eq y ]]
[ x -ne y ]
[[ x -ne y ]]
[ x -lt y ]
[[ x -lt y ]]
[ x -le y ]
[[ x -le y ]]
[ x -gt y ]
[[ x -gt y ]]
[ x -ge y ]
[[ x -ge y ]]
[ x -ab y ]
[[ x -ab y ]]
[ x -fx y ]
[[ x -fx y ]]
[ x -zz y ]
[[ x -zz y ]]"#,
        r#"bu	[
--	 x -a y 
bu	]

kw	[[
--	 x -a y 
kw	]]

bu	[
--	 x -b y 
bu	]

kw	[[
--	 x -b y 
kw	]]

bu	[
--	 x -c y 
bu	]

kw	[[
--	 x -c y 
kw	]]

bu	[
--	 x -d y 
bu	]

kw	[[
--	 x -d y 
kw	]]

bu	[
--	 x -e y 
bu	]

kw	[[
--	 x -e y 
kw	]]

bu	[
--	 x -f y 
bu	]

kw	[[
--	 x -f y 
kw	]]

bu	[
--	 x -g y 
bu	]

kw	[[
--	 x -g y 
kw	]]

bu	[
--	 x -h y 
bu	]

kw	[[
--	 x -h y 
kw	]]

bu	[
--	 x -i y 
bu	]

kw	[[
--	 x -i y 
kw	]]

bu	[
--	 x -j y 
bu	]

kw	[[
--	 x -j y 
kw	]]

bu	[
--	 x -k y 
bu	]

kw	[[
--	 x -k y 
kw	]]

bu	[
--	 x -l y 
bu	]

kw	[[
--	 x -l y 
kw	]]

bu	[
--	 x -m y 
bu	]

kw	[[
--	 x -m y 
kw	]]

bu	[
--	 x -n y 
bu	]

kw	[[
--	 x -n y 
kw	]]

bu	[
--	 x -o y 
bu	]

kw	[[
--	 x -o y 
kw	]]

bu	[
--	 x -p y 
bu	]

kw	[[
--	 x -p y 
kw	]]

bu	[
--	 x -q y 
bu	]

kw	[[
--	 x -q y 
kw	]]

bu	[
--	 x -r y 
bu	]

kw	[[
--	 x -r y 
kw	]]

bu	[
--	 x -s y 
bu	]

kw	[[
--	 x -s y 
kw	]]

bu	[
--	 x -t y 
bu	]

kw	[[
--	 x -t y 
kw	]]

bu	[
--	 x -u y 
bu	]

kw	[[
--	 x -u y 
kw	]]

bu	[
--	 x -v y 
bu	]

kw	[[
--	 x -v y 
kw	]]

bu	[
--	 x -w y 
bu	]

kw	[[
--	 x -w y 
kw	]]

bu	[
--	 x -x y 
bu	]

kw	[[
--	 x -x y 
kw	]]

bu	[
--	 x -y y 
bu	]

kw	[[
--	 x -y y 
kw	]]

bu	[
--	 x -z y 
bu	]

kw	[[
--	 x -z y 
kw	]]

bu	[
--	 x -A y 
bu	]

kw	[[
--	 x -A y 
kw	]]

bu	[
--	 x -B y 
bu	]

kw	[[
--	 x -B y 
kw	]]

bu	[
--	 x -C y 
bu	]

kw	[[
--	 x -C y 
kw	]]

bu	[
--	 x -D y 
bu	]

kw	[[
--	 x -D y 
kw	]]

bu	[
--	 x -E y 
bu	]

kw	[[
--	 x -E y 
kw	]]

bu	[
--	 x -F y 
bu	]

kw	[[
--	 x -F y 
kw	]]

bu	[
--	 x -G y 
bu	]

kw	[[
--	 x -G y 
kw	]]

bu	[
--	 x -H y 
bu	]

kw	[[
--	 x -H y 
kw	]]

bu	[
--	 x -I y 
bu	]

kw	[[
--	 x -I y 
kw	]]

bu	[
--	 x -J y 
bu	]

kw	[[
--	 x -J y 
kw	]]

bu	[
--	 x -K y 
bu	]

kw	[[
--	 x -K y 
kw	]]

bu	[
--	 x -L y 
bu	]

kw	[[
--	 x -L y 
kw	]]

bu	[
--	 x -M y 
bu	]

kw	[[
--	 x -M y 
kw	]]

bu	[
--	 x -N y 
bu	]

kw	[[
--	 x -N y 
kw	]]

bu	[
--	 x -O y 
bu	]

kw	[[
--	 x -O y 
kw	]]

bu	[
--	 x -P y 
bu	]

kw	[[
--	 x -P y 
kw	]]

bu	[
--	 x -Q y 
bu	]

kw	[[
--	 x -Q y 
kw	]]

bu	[
--	 x -R y 
bu	]

kw	[[
--	 x -R y 
kw	]]

bu	[
--	 x -S y 
bu	]

kw	[[
--	 x -S y 
kw	]]

bu	[
--	 x -T y 
bu	]

kw	[[
--	 x -T y 
kw	]]

bu	[
--	 x -U y 
bu	]

kw	[[
--	 x -U y 
kw	]]

bu	[
--	 x -V y 
bu	]

kw	[[
--	 x -V y 
kw	]]

bu	[
--	 x -W y 
bu	]

kw	[[
--	 x -W y 
kw	]]

bu	[
--	 x -X y 
bu	]

kw	[[
--	 x -X y 
kw	]]

bu	[
--	 x -Y y 
bu	]

kw	[[
--	 x -Y y 
kw	]]

bu	[
--	 x -Z y 
bu	]

kw	[[
--	 x -Z y 
kw	]]

bu	[
--	 x 
ot	-nt
--	 y 
bu	]

kw	[[
--	 x 
ot	-nt
--	 y 
kw	]]

bu	[
--	 x 
ot	-ot
--	 y 
bu	]

kw	[[
--	 x 
ot	-ot
--	 y 
kw	]]

bu	[
--	 x 
ot	-ef
--	 y 
bu	]

kw	[[
--	 x 
ot	-ef
--	 y 
kw	]]

bu	[
--	 x 
ot	-eq
--	 y 
bu	]

kw	[[
--	 x 
ot	-eq
--	 y 
kw	]]

bu	[
--	 x 
ot	-ne
--	 y 
bu	]

kw	[[
--	 x 
ot	-ne
--	 y 
kw	]]

bu	[
--	 x 
ot	-lt
--	 y 
bu	]

kw	[[
--	 x 
ot	-lt
--	 y 
kw	]]

bu	[
--	 x 
ot	-le
--	 y 
bu	]

kw	[[
--	 x 
ot	-le
--	 y 
kw	]]

bu	[
--	 x 
ot	-gt
--	 y 
bu	]

kw	[[
--	 x 
ot	-gt
--	 y 
kw	]]

bu	[
--	 x 
ot	-ge
--	 y 
bu	]

kw	[[
--	 x 
ot	-ge
--	 y 
kw	]]

bu	[
--	 x -ab y 
bu	]

kw	[[
--	 x -ab y 
kw	]]

bu	[
--	 x -fx y 
bu	]

kw	[[
--	 x -fx y 
kw	]]

bu	[
--	 x -zz y 
bu	]

kw	[[
--	 x -zz y 
kw	]]

"#,
    ),
    (
        r#"bash/unary operators of test expressions"#,
        r#"bash"#,
        false,
        r#"[ -a y ]
[[ -a y ]]
[ -b y ]
[[ -b y ]]
[ -c y ]
[[ -c y ]]
[ -d y ]
[[ -d y ]]
[ -e y ]
[[ -e y ]]
[ -f y ]
[[ -f y ]]
[ -g y ]
[[ -g y ]]
[ -h y ]
[[ -h y ]]
[ -i y ]
[[ -i y ]]
[ -j y ]
[[ -j y ]]
[ -k y ]
[[ -k y ]]
[ -l y ]
[[ -l y ]]
[ -m y ]
[[ -m y ]]
[ -n y ]
[[ -n y ]]
[ -o y ]
[[ -o y ]]
[ -p y ]
[[ -p y ]]
[ -q y ]
[[ -q y ]]
[ -r y ]
[[ -r y ]]
[ -s y ]
[[ -s y ]]
[ -t y ]
[[ -t y ]]
[ -u y ]
[[ -u y ]]
[ -v y ]
[[ -v y ]]
[ -w y ]
[[ -w y ]]
[ -x y ]
[[ -x y ]]
[ -y y ]
[[ -y y ]]
[ -z y ]
[[ -z y ]]
[ -A y ]
[[ -A y ]]
[ -B y ]
[[ -B y ]]
[ -C y ]
[[ -C y ]]
[ -D y ]
[[ -D y ]]
[ -E y ]
[[ -E y ]]
[ -F y ]
[[ -F y ]]
[ -G y ]
[[ -G y ]]
[ -H y ]
[[ -H y ]]
[ -I y ]
[[ -I y ]]
[ -J y ]
[[ -J y ]]
[ -K y ]
[[ -K y ]]
[ -L y ]
[[ -L y ]]
[ -M y ]
[[ -M y ]]
[ -N y ]
[[ -N y ]]
[ -O y ]
[[ -O y ]]
[ -P y ]
[[ -P y ]]
[ -Q y ]
[[ -Q y ]]
[ -R y ]
[[ -R y ]]
[ -S y ]
[[ -S y ]]
[ -T y ]
[[ -T y ]]
[ -U y ]
[[ -U y ]]
[ -V y ]
[[ -V y ]]
[ -W y ]
[[ -W y ]]
[ -X y ]
[[ -X y ]]
[ -Y y ]
[[ -Y y ]]
[ -Z y ]
[[ -Z y ]]
[ -nt y ]
[[ -nt y ]]
[ -eq y ]
[[ -eq y ]]
[ -ab y ]
[[ -ab y ]]
[ -fx y ]
[[ -fx y ]]
[ -zz y ]
[[ -zz y ]]"#,
        r#"bu	[
--	 
ot	-a
--	 y 
bu	]

kw	[[
--	 
ot	-a
--	 y 
kw	]]

bu	[
--	 
ot	-b
--	 y 
bu	]

kw	[[
--	 
ot	-b
--	 y 
kw	]]

bu	[
--	 
ot	-c
--	 y 
bu	]

kw	[[
--	 
ot	-c
--	 y 
kw	]]

bu	[
--	 
ot	-d
--	 y 
bu	]

kw	[[
--	 
ot	-d
--	 y 
kw	]]

bu	[
--	 
ot	-e
--	 y 
bu	]

kw	[[
--	 
ot	-e
--	 y 
kw	]]

bu	[
--	 
ot	-f
--	 y 
bu	]

kw	[[
--	 
ot	-f
--	 y 
kw	]]

bu	[
--	 
ot	-g
--	 y 
bu	]

kw	[[
--	 
ot	-g
--	 y 
kw	]]

bu	[
--	 
ot	-h
--	 y 
bu	]

kw	[[
--	 
ot	-h
--	 y 
kw	]]

bu	[
--	 -i y 
bu	]

kw	[[
--	 -i y 
kw	]]

bu	[
--	 -j y 
bu	]

kw	[[
--	 -j y 
kw	]]

bu	[
--	 
ot	-k
--	 y 
bu	]

kw	[[
--	 
ot	-k
--	 y 
kw	]]

bu	[
--	 -l y 
bu	]

kw	[[
--	 -l y 
kw	]]

bu	[
--	 -m y 
bu	]

kw	[[
--	 -m y 
kw	]]

bu	[
--	 
ot	-n
--	 y 
bu	]

kw	[[
--	 
ot	-n
--	 y 
kw	]]

bu	[
--	 
ot	-o
--	 y 
bu	]

kw	[[
--	 
ot	-o
--	 y 
kw	]]

bu	[
--	 
ot	-p
--	 y 
bu	]

kw	[[
--	 
ot	-p
--	 y 
kw	]]

bu	[
--	 -q y 
bu	]

kw	[[
--	 -q y 
kw	]]

bu	[
--	 
ot	-r
--	 y 
bu	]

kw	[[
--	 
ot	-r
--	 y 
kw	]]

bu	[
--	 
ot	-s
--	 y 
bu	]

kw	[[
--	 
ot	-s
--	 y 
kw	]]

bu	[
--	 
ot	-t
--	 y 
bu	]

kw	[[
--	 
ot	-t
--	 y 
kw	]]

bu	[
--	 
ot	-u
--	 y 
bu	]

kw	[[
--	 
ot	-u
--	 y 
kw	]]

bu	[
--	 
ot	-v
--	 y 
bu	]

kw	[[
--	 
ot	-v
--	 y 
kw	]]

bu	[
--	 
ot	-w
--	 y 
bu	]

kw	[[
--	 
ot	-w
--	 y 
kw	]]

bu	[
--	 
ot	-x
--	 y 
bu	]

kw	[[
--	 
ot	-x
--	 y 
kw	]]

bu	[
--	 -y y 
bu	]

kw	[[
--	 -y y 
kw	]]

bu	[
--	 
ot	-z
--	 y 
bu	]

kw	[[
--	 
ot	-z
--	 y 
kw	]]

bu	[
--	 -A y 
bu	]

kw	[[
--	 -A y 
kw	]]

bu	[
--	 -B y 
bu	]

kw	[[
--	 -B y 
kw	]]

bu	[
--	 -C y 
bu	]

kw	[[
--	 -C y 
kw	]]

bu	[
--	 -D y 
bu	]

kw	[[
--	 -D y 
kw	]]

bu	[
--	 -E y 
bu	]

kw	[[
--	 -E y 
kw	]]

bu	[
--	 -F y 
bu	]

kw	[[
--	 -F y 
kw	]]

bu	[
--	 
ot	-G
--	 y 
bu	]

kw	[[
--	 
ot	-G
--	 y 
kw	]]

bu	[
--	 -H y 
bu	]

kw	[[
--	 -H y 
kw	]]

bu	[
--	 -I y 
bu	]

kw	[[
--	 -I y 
kw	]]

bu	[
--	 -J y 
bu	]

kw	[[
--	 -J y 
kw	]]

bu	[
--	 -K y 
bu	]

kw	[[
--	 -K y 
kw	]]

bu	[
--	 
ot	-L
--	 y 
bu	]

kw	[[
--	 
ot	-L
--	 y 
kw	]]

bu	[
--	 -M y 
bu	]

kw	[[
--	 -M y 
kw	]]

bu	[
--	 
ot	-N
--	 y 
bu	]

kw	[[
--	 
ot	-N
--	 y 
kw	]]

bu	[
--	 
ot	-O
--	 y 
bu	]

kw	[[
--	 
ot	-O
--	 y 
kw	]]

bu	[
--	 -P y 
bu	]

kw	[[
--	 -P y 
kw	]]

bu	[
--	 -Q y 
bu	]

kw	[[
--	 -Q y 
kw	]]

bu	[
--	 
ot	-R
--	 y 
bu	]

kw	[[
--	 
ot	-R
--	 y 
kw	]]

bu	[
--	 
ot	-S
--	 y 
bu	]

kw	[[
--	 
ot	-S
--	 y 
kw	]]

bu	[
--	 -T y 
bu	]

kw	[[
--	 -T y 
kw	]]

bu	[
--	 -U y 
bu	]

kw	[[
--	 -U y 
kw	]]

bu	[
--	 -V y 
bu	]

kw	[[
--	 -V y 
kw	]]

bu	[
--	 -W y 
bu	]

kw	[[
--	 -W y 
kw	]]

bu	[
--	 -X y 
bu	]

kw	[[
--	 -X y 
kw	]]

bu	[
--	 -Y y 
bu	]

kw	[[
--	 -Y y 
kw	]]

bu	[
--	 -Z y 
bu	]

kw	[[
--	 -Z y 
kw	]]

bu	[
--	 -nt y 
bu	]

kw	[[
--	 -nt y 
kw	]]

bu	[
--	 -eq y 
bu	]

kw	[[
--	 -eq y 
kw	]]

bu	[
--	 -ab y 
bu	]

kw	[[
--	 -ab y 
kw	]]

bu	[
--	 -fx y 
bu	]

kw	[[
--	 -fx y 
kw	]]

bu	[
--	 -zz y 
bu	]

kw	[[
--	 -zz y 
kw	]]

"#,
    ),
];
