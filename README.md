# cymraeg-ipa-rust-crate-lib

Convert text from Cymraeg/Welsh to International Phonetic Association (IPA).

Cymraeg to IPA highlights:

- ll: Voiceless alveolar lateral fricative, represented as [ɬ].
- dd: Voiced dental fricative, similar to the 'th' in "this", represented as [ð].
- ch: Voiceless velar fricative, similar to the 'ch' in "loch", represented as [x].
- w: Can be a vowel or a consonant, [ʊ, uː, w].
- i: Can be a vowel or a consonant, [ɪ, iː].
- y: Often pronounced as a schwa [ə] or a short 'i' sound [ɪ].
- vowels with an acute accent (´) usually indicate a long vowel sound.



Run:

```sh
cargo run
```

Output:

```stdout
Cymraeg: llan         → IPA: ɬan          (Voiceless alveolar lateral fricative)
Cymraeg: llanelli     → IPA: ɬanɛɬɪ       (Town name with double ll)
Cymraeg: dydd         → IPA: dɪð          (Word ending with dd)
Cymraeg: bach         → IPA: bax          (Word with ch digraph)
Cymraeg: cymru        → IPA: kəmrɪ        (Wales)
Cymraeg: cymraeg      → IPA: kəmraɛɡ      (Cymraeg language)
Cymraeg: draig        → IPA: draɪɡ        (Dragon)
Cymraeg: ddraig       → IPA: ðraɪɡ        (The dragon (with mutation))
Cymraeg: castell      → IPA: kastɛɬ       (Castle)
Cymraeg: ffenestr     → IPA: fɛnɛstr      (Window)
Cymraeg: tân          → IPA: taːn         (Fire (with accent))
Cymraeg: tŵr          → IPA: tuːr         (Tower (with circumflex))
```

Cymraeg to IPA examples TODO:

```csv
main,main
nain,nain
mawr,maur
nawr,naur
llom,ɬɔm
llon,ɬɔn
llong,ɬɔŋ
fy mhant,vəmɦant
fy nhant,vənɦant
fu nghant,vəŋɦant
fy mhost,vəmɦoʂt
fy nhost,vənɦoʂt
fy nghost,vəŋɦoʂt
fy mhib,vəmɦib
fy nghib,vəŋɦib
pan,pan
tan,tan
can,kan
pen,pɛn
cen,kɛn
pib,pib
cib,kib
post,post
tost,tost
cost,kosst
pwt,put
twt,tutʰ
cwt,kutʰ
ban,ban
dan,dan
gan,gan
dŵr,duːr
gŵr,guːr
drom,dɾom
grom,gɾom
goch,gox
boch,box
pabell,pabɛɬ
y pabell,əbabɛɬ
pedol,pɛdol
ei bedol,ibɛdol
pêl,pɛ̝ːl
y bêl,əbɛ̝ːl
pont,pɔntʰ
y bont,əbɔntʰ
punt,pɪntʰ
y bunt,əbɪntʰ
pwll,puɬ
ei bwll,ibuɬ
pysgoden,pəsgodɛn
ei bysgoden,ibəsgodɛn
taith,taiθ
y daith,ədaiθ
teisen,tɛiʃɛn
y deisen,ədɛiʃɛn
tîm,tim
ei dîm,idim
torth,tɔːrθ
y dorth,ədɔːrθ
tudalen,tɪdalɛn
y dudalen,ədidalɛn
twll,tuɬ
ei dwll,iduɬ
tŷ,ti 
ei dŷ,idi 
cath,kʰaθ
ei gath,igaθ
ceg,kɛg
ei geg,igɛg
ci ,kiː
ei gi,igiː
corff,korf
ei gorff,igorf
cunnog,kɪnɔg
ei gunnog,igɪnɔg
cwm,kum
ei gwm,igum
cyllell,kəɬɛɬ
y gyllell,igəɬɛɬ
barf,barv
bardd,barð
prif,priv
pridd,prið
wyf,uiv
gwydd,guið
ei phost,ifost
ei thost,iθost
ffon,fon
y thon,iθon
sad,sad
llad,ɬad
soddi,soði
llodi,ɬodi
sw,su
llw,ɬu
calon,kalon
ei chalon,ixalon
cegin,kɛgɪn
ei chegin,ixɛgɪn
cinio ,kɪnɪoː
ei chinio,ixɪnɪoː
coron,kɔron
ei choron,ixɔron
cwch,kux
ei chwch,ixux
cyllell,kəɬɛɬ
ei chyllell,ixəɬɛɬ
llan,ɬan
lan,lan
llestr,ɬɛstə˞
ei lestr,ilɛstə˞
lliw,ɬiu
ei liw,iliu
llo,ɬo 
ei lo,ilo
llun,ɬin
ei lun,ilin
llyfr,ɬɪvə˞
ei lyfr,ilɪvə˞
llwybr,ɬuːbr
ei lwybr,iluːbr
rhaff,r̥ʰaf
hen raf,hɛnraf
rhew,r̥ʰɛu
ei rew,irɛu
rhif,r̥ʰiv
ei rif,iriv
rhosyn,r̥ʰosən
ei rosyn,irosən
rhyfel,r̥ʰəvɛl
ei ryfel,irəvɛl
rhwystr ,r̥ʰuəstə˞
ei rwystr,iruəstə˞
haf,hav
heol,hɛol
hogyn,hogən
hwyr,huir
hydref,hədrɛv
pan,pan
pen,pɛn
tin,tɪn
ton,tɔn
tun,tɪn
twn,tun
hyn,hɪn
yr,ər
dâr,daːr
pâr,paːr
câr,kaːr
pêr,pɛːr
hên,hɛən
pig,pig
dôr,doːr
côr,koːr
pûr,pir
dŵr,duːr
din,din
arien,ariɛn
ei harien,ihariɛn
enw,ɛnu
ei henw,ihɛnu
iâr,iar
ei hiâr,ihiar
oen,ɔɪn
ei hoen,ihɔɪn
uffern,ufɛrn
ei huffern,ihufɛrn
wats,wats
ei wats,ihuats
ynys,ənəs
ei hynys,ihənəs
llyfr,ɬəvə˞
cegin,kɛgɪn
teisen,tɛiʃɛn
pysgoden,pəsgodɛn
cawr,kaur
halen,halɛn
```
