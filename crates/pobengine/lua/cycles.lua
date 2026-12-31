-- Vòng đánh của từng skill: đòn nào nối đòn nào, đòn nào đi kèm, thứ gì cần điều kiện. Dùng ở `CYCLE` trong runeglass_pob.lua.
-- PoB chỉ cho DPS của MỘT phần skill. Bảng này nói cách ghép các phần thành sát thương thật lên một mục tiêu đứng yên (boss).
-- Nguồn: mô tả và dòng chỉ số trong từ điển game (crates/buildgen/data/codex/skills.json), nhãn phần skill trong dữ liệu PoB.
-- Skill có nhiều phần mà mô tả không nói rõ thì KHÔNG đoán: không ghi vào đây, app dùng số của
-- phần PoB và báo là chưa rõ cách ghép.
--
-- Khoá là id skill của PoB. Mỗi mục:
--   seq    đòn nối nhau, mỗi đòn chiếm thời gian đánh riêng: {nhãn, số lần, hits = số nhát trúng mỗi lần (PoB chỉ tính một),
--          dual = thay cho hits khi cầm hai vũ khí, time = giây mỗi lần, khi nhịp của PoB là nhịp nhát trúng chứ không phải nhịp ra đòn}
--   also   đi kèm mỗi lần đánh, không tốn thêm thời gian: {nhãn, hits, delay = giây chờ, per = "cycle" nếu một lần mỗi vòng}
--   lasting sát thương kéo dài có sẵn trên mục tiêu, không cộng dồn theo số lần đánh: {nhãn}
--   others chỉ trúng quái khác quanh mục tiêu: {nhãn}. Tính vào dọn quái, không tính vào DPS
--   wait   số nhịp đánh phải dành cho skill khác trong mỗi vòng (skill kích nổ)
--   uses   skill khác mà vòng này cần, để nói cho người chơi: "detonator", "timing", "shades"
--   fed    thay cho các mục trên khi build có skill gây Engulfed in Darkness
--   ambush đòn khi Ambush gồm những phần nào, khi PoB không có phần riêng tên "Ambushing": {{nhãn, dual = số nhát khi cầm hai vũ khí}}
--   counts chỉ số PoB bỏ qua mà bảng này đã tính, để app không báo là còn thiếu
--   needs  phần chỉ có khi đủ điều kiện, chưa tính: {[nhãn] = mã điều kiện}
CYCLES = {
	-- Chuỗi đòn
	TempestFlurryPlayer = { seq = { { "Normal Strikes", 2 }, { "Third Strike", 1, hits = 3 }, { "Fourth Strike", 1 } } },
	IceStrikePlayer = { seq = { { "Normal Strikes", 2 }, { "Third Strike", 1 } } },
	RapidAssaultPlayer = { seq = { { "Normal Strikes", 5 }, { "Final Strike", 1 } }, needs = { Explosion = "detonator" } },
	PerforatePlayer = { seq = { { "Strikes", 2 }, { "Drill", 1, time = 0.8 } }, needs = { ["Blood Waves"] = "ready", ["Sand Disks"] = "ready" } },
	-- Cầm hai vũ khí thì đòn 1 và đòn 3 trúng bằng cả hai: 5 nhát cho 3 đòn. Đòn 3 tạo một Shade lướt qua quái.
	ShadowAssaultPlayer = { seq = { { "Strikes", 3, dual = 5 / 3 } }, also = { { "Shade Dash", per = "cycle" } }, uses = "shades",
		-- Ambush: đánh ngay đòn 3.
		ambush = { { "Strikes", dual = 2 }, { "Shade Dash" } }, counts = { "display_attack_X_hits_with_both_weapons_while_dual_wielding", "active_skill_skips_to_final_strike_when_ambushing" } },
	RollingSlamPlayer = { seq = { { "First Slam", 1 }, { "Second Slam", 1 } } },

	-- Đòn trễ hoặc vụ nổ đi kèm mỗi lần đánh
	StormcallerArrowPlayer = { seq = { { "Arrow", 1 } }, also = { { "Bolt", delay = 1.5 } } },
	EarthquakePlayer = { seq = { { "Impact", 1 } }, also = { { "Aftershock", delay = 4 } } },
	SiegeCascadePlayer = { seq = { { "Impact", 1 } }, also = { { "Explosion", delay = 1 } } },
	EssenceDrainPlayer = { seq = { { "Projectile", 1 } }, lasting = { { "Damage over Time" } } },
	TornadoShotPlayer = { seq = { { "Impact", 1 } }, lasting = { { "Tornado" } } },
	VineArrowPlayer = { seq = { { "Impact", 1 } }, lasting = { { "Vines" } } },
	StormLancePlayer = { seq = { { "Projectile", 1 } }, lasting = { { "Lodged Spear" } }, needs = { ["Frenzy-Charged"] = "frenzy", Detonation = "detonator" } },
	-- PoB đã cộng mỗi tầng một aftershock ngay trong phần Impact.
	SuperchargedSlamPlayer = { seq = { { "Impact", 1 } } },
	PerfectStrikePlayer = { seq = { { "Perfect Strike", 1 } }, uses = "timing" },

	-- Cần skill khác kích nổ: một nhịp dành cho skill đó
	GasArrowPlayer = { seq = { { "Arrow", 1 } }, also = { { "Explosion" } }, wait = 1, uses = "detonator" },
	StormblastBoltsPlayer = { seq = { { "Impact", 1 } }, needs = { Explosion = "detonator" } },

	-- Phần phụ chỉ trúng quái khác
	LightningArrowPlayer = { seq = { { "Projectile", 1 } }, others = { { "Beam" } } },
	LightningSpearPlayer = { seq = { { "Spear", 1 } }, others = { { "Lightning Bolts" } } },
	GalvanicRoundsPlayer = { seq = { { "Projectile", 1 } }, others = { { "Beam" } } },
	IceShotPlayer = { seq = { { "Arrow", 1 } }, others = { { "Shards" } } },
	MoltenBlastPlayer = { seq = { { "Projectile", 1 } }, others = { { "Shrapnel" } } },

	-- Phần mạnh chỉ có khi đủ điều kiện
	FangsOfFrostPlayer = { seq = { { "Stab", 1 } }, needs = { Explosion = "parried" } },
	ChannelledBloodiedBladePlayer = { seq = { { "Strikes", 1 } }, needs = { Explosion = "parried" } },
	BoneshatterPlayer = { seq = { { "Initial Strike", 1 } }, needs = { Shockwave = "primed" } },
	WingBlastPlayer = { seq = { { "Wing Blast", 1 } }, needs = { Shockwave = "primed" } },
	FallingThunderPlayer = { seq = { { "Melee", 1 } }, needs = { Projectile = "power" } },
	GlacialLancePlayer = { seq = { { "Spear", 1 } }, needs = { Explosion = "frenzy" } },
	ChannelledSandScourPlayer = { seq = { { "Strike", 1 } }, needs = { ["Sand Disks"] = "frenzy" } },
	WhirlwindLancePlayer = { seq = { { "Spear", 1 } }, needs = { Whirlwind = "collapse" } },
	FuriousSlamPlayer = { seq = { { "Base", 1 } }, needs = { Enraged = "rage" } },
	ChargedSlashPlayer = { seq = { { "Base", 1 } }, needs = { ["Readied Spin"] = "ready", Projectiles = "ready" } },
	PlasmaBlastPlayer = { seq = { { "Projectile", 1 } }, needs = { Explosion = "terrain" } },
	FrostboltPlayer = { seq = { { "Projectile", 1 } }, needs = { Explosion = "terrain" } },
	FirestormPlayer = { seq = { { "Firestorm", 1 } }, needs = { ["Ice Bolts"] = "infusion", ["Lightning Bolts"] = "infusion" } },
	CometPlayer = { seq = { { "Comet", 1 } }, needs = { ["Fire-Infused"] = "infusion" } },
	SparkPlayer = { seq = { { "Base", 1 } }, needs = { ["Cold-Infused"] = "infusion" } },
	IceNovaPlayer = { seq = { { "Ice Nova", 1 } }, needs = { ["Cold-Infused"] = "infusion" } },
	-- Quả cầu và vụ nổ là một: chữ trên gem chỉ có một dòng sát thương.
	FireballPlayer = { seq = { { "Explosion", 1 } }, needs = { Firebolts = "infusion" } },
	EmberFusilladePlayer = { seq = { { "Explosion", 1 } }, needs = { Beam = "infusion" } },
	OilBarragePlayer = { seq = { { "Base", 1 } }, needs = { Empowered = "power" } },
	EarthshatterPlayer = { seq = { { "Slam", 1 } }, needs = { Explosion = "warcry" } },
	BladeOfNightPlayer = { seq = { { "Normal Strikes", 1 } }, needs = { Ambushing = "stealth", ["Grasp of Darkness"] = "engulfed" } },
	-- Xoay hai vòng, mỗi vòng một nhát; cầm hai vũ khí thêm một nhát tay chính.
	ShadowExtractionPlayer = { seq = { { "Shadow Extraction", 1, hits = 2, dual = 3 } }, needs = { Backstab = "consume" },
		counts = { "display_hits_X_additional_times_while_dual_wielding" },
		-- Boss chịu được 3 lần Consume mỗi lần bị Engulfed (2 lần thêm với quái Unique), nên cứ 3 lần đánh thì một nhịp để gây lại.
		fed = { also = { { "Backstab" } }, wait = 1 / 3, uses = "engulf", needs = {} } },
	WolfCrossSlashPlayer = { seq = { { "Cross Slash", 1 } }, needs = { Shockwave = "marked" } },
}

-- ===== Charge và Infusion =====
-- Dùng ở `FUEL` trong runeglass_pob.lua. Nguồn của cả hai bảng: chữ và dòng chỉ số trên gem (crates/buildgen/data/codex/skills.json), bảng "Charge: ai
-- tạo, ai tiêu" và "Infusion và Archon" trong docs/game/CO_CHE_CLASS.md. Skill không có ở đây thì app không tính Charge hay Infusion cho nó.
--
-- Skill chính tiêu gì, và được thêm gì ở lần dùng có tiêu:
--   kinds     loại nó tiêu
--   all       một lần dùng tiêu hết số đang có; không ghi là mỗi lần một cái
--   required  không có thì không dùng được
--   blocks    "You cannot gain ... Charges while using this Skill": nguồn cần chính đòn của skill này (mark, Freeze) thì không cho gì
--   seconds   cứ bấy nhiêu giây tiêu một cái (skill giữ nút)
--   casts     bấy nhiêu lần niệm mới tiêu một cái
--   packs     phần được thêm chỉ trúng quái khác quanh mục tiêu, hoặc chỉ rộng hơn: tính vào dọn quái, không tính vào DPS lên boss
--   none      phần được thêm chưa tính được, `why` là mã lý do
--   strikes   tên mod của PoB cho số nhát thêm theo Charge; `first` là số nhát khi không có
--   config    ô của PoB bật phần được thêm
--   with      {[loại] = các mục thay cho vòng đánh trong `CYCLES`; add = phần kéo dài cộng thêm vào `lasting`}
FUEL_USES = {
	LightningSpearPlayer = { kinds = { "Frenzy" }, packs = true, with = { Frenzy = { others = { { "Lightning Bolts", hits = 3 } } } } },
	-- PoB tự cộng số mũi tên. Mưa không dày hơn mà rơi lâu hơn (`FUEL.lasts`).
	RainOfArrowsPlayer = { kinds = { "Frenzy" } },
	-- Mảnh băng của mũi giáo đầu tiên nổ sau 1 giây. Bao nhiêu mảnh trúng thì chưa rõ: tính một. giả định: fuel_one_hit
	GlacialLancePlayer = { kinds = { "Frenzy" }, with = { Frenzy = { also = { { "Explosion", delay = 1 } } } } },
	-- Giáo cắm 1,5 giây, 0,2 giây một tia, hết giờ thì tự Detonate; coi như thay giáo cắm thường. giả định: fuel_one_hit
	StormLancePlayer = { kinds = { "Frenzy" }, with = { Frenzy = { also = { { "Frenzy-Charged", hits = 7, delay = 1.5 }, { "Detonation", delay = 1.5 } }, lasting = {} } } },
	-- Thêm một tầng cho cơn lốc, mà lốc chỉ gây sát thương khi có người bước vào.
	WhirlwindLancePlayer = { kinds = { "Frenzy" }, none = true, why = "collapse" },
	ChannelledBloodiedBladePlayer = { kinds = { "Frenzy" }, with = { Frenzy = { also = { { "Explosion" } } } } },
	EvisceratePlayer = { kinds = { "Frenzy" }, all = true, required = true, blocks = true, strikes = "EviscerateStrikes", first = 0 },
	-- Bắn 3 Projectile mỗi Charge, xuyên mọi mục tiêu: tính một phát trúng. giả định: fuel_one_hit
	FallingThunderPlayer = { kinds = { "Power" }, all = true, with = { Power = { also = { { "Projectile" } } } } },
	FlickerStrikePlayer = { kinds = { "Power" }, all = true, blocks = true, strikes = "AdditionalFlickersPerPowerCharge", first = 1 },
	-- Power Charge chỉ làm vụ nổ rộng hơn.
	BonestormPlayer = { kinds = { "Power" }, all = true, none = true, why = "area" },
	OilBarragePlayer = { kinds = { "Power" }, blocks = true, seconds = 1.5, with = { Power = { seq = { { "Empowered", 1 } } } } },
	ArcPlayer = { kinds = { "Lightning" }, config = "arcLightningInfused" },
	-- Một Infusion cho cả loạt, một loạt tối đa 10 Ember. giả định: fuel_fusillade
	EmberFusilladePlayer = { kinds = { "Lightning" }, casts = 10, with = { Lightning = { also = { { "Beam" } } } } },
	CometPlayer = { kinds = { "Fire" }, with = { Fire = { seq = { { "Fire-Infused", 1 } } } } },
	FireballPlayer = { kinds = { "Fire" }, packs = true, with = { Fire = { others = { { "Firebolts" } } } } },
	SparkPlayer = { kinds = { "Cold" }, with = { Cold = { seq = { { "Cold-Infused", 1 } } } } },
	-- Vụ nổ của vùng Chilled Ground có bán kính riêng, khác vòng Nova: cộng thêm chứ không thay. giả định: fuel_one_hit
	IceNovaPlayer = { kinds = { "Cold" }, with = { Cold = { also = { { "Cold-Infused" } } } } },
	-- Fire: 100% more sát thương, rơi nhanh gấp đôi nhưng mỗi mục tiêu chỉ trúng cách nhau 0,15 giây (thường là 0,2 giây một quả).
	FirestormPlayer = { kinds = { "Fire", "Cold", "Lightning" }, with = {
		Fire = { seq = { { "Firestorm", 1, hits = 2 * 0.2 / 0.15 } } }, Cold = { add = { { "Ice Bolts" } } }, Lightning = { add = { { "Lightning Bolts" } } },
	} },
}

-- Skill tạo ra gì:
--   kind    loại, `gain` số cái mỗi lần (mặc định 1)
--   wait    phải chờ gì mới có, xem `FUEL.source`: "crit" (mark được chí mạng), "buildup" (Freeze, Electrocute, Pin), "orb" (bắn hết 6 tia hoặc hết giờ),
--           "bomb" (gây đủ sát thương cho mầm nổ), "fuse" (nổ sau `seconds` giây), "shock" (quái đang bị Shock)
--   least   nhanh nhất bao nhiêu giây một lần, ngoài thời gian hồi của skill
--   own     chỉ có nhờ đòn của skill chính
--   timed   người chơi phải canh lúc dùng
--   kill    chỉ có khi giết được quái, hoặc khi quái đã xuống dưới ngưỡng Cull: đánh boss một mình thì không có
--   never   build app dựng không tạo ra được điều kiện của nó: mã lý do
FUEL_SOURCES = {
	-- Boss là Unique nên cho 3.
	SnipersMarkPlayer = { kind = "Frenzy", gain = 3, wait = "crit", own = true, timed = true },
	CombatFrenzyPlayer = { kind = "Frenzy", wait = "buildup", least = 6.1, own = true },
	OrbOfStormsPlayer = { kind = "Lightning", wait = "orb", bolts = 6, pulse = 4 },
	LivingBombPlayer = { kind = "Fire", wait = "bomb", threshold = 2 },
	FrostBombPlayer = { kind = "Cold", wait = "fuse", seconds = 4 },
	SiphoningStrikePlayer = { kind = "Power", wait = "shock", timed = true },
	LightningWarpPlayer = { kind = "Lightning", kill = true },
	RendingDashPlayer = { kind = "Frenzy", kill = true },
	KillingPalmPlayer = { kind = "Power", kill = true },
	PowerSiphonPlayer = { kind = "Power", kill = true },
	SummonMistRavenPlayer = { kind = "Frenzy", kill = true },
	CullTheWeakPlayer = { kind = "Frenzy", kill = true },
	WyvernDevourPlayer = { kind = "Power", kill = true },
	ProfaneRitualPlayer = { kind = "Power", kill = true },
	EngagePlayer = { kind = "Frenzy", never = "parried" },
	DisengagePlayer = { kind = "Frenzy", never = "parried" },
	WingBlastPlayer = { kind = "Power", never = "primed" },
	BloodRagePlayer = { kind = "Frenzy", never = "rage" },
	-- Chữ trên gem không nói để lại Infusion loại nào.
	SnapPlayer = { never = "type" },
	-- Remnant phải nhặt và chỉ có 5% cơ hội mỗi lần gây được Shock, Ignite lên quái chưa bị: không đáng kể khi đánh một boss. giả định: fuel_pickup
	SiphonElementsPlayer = { never = "pickup" },
}

-- Skill không làm gì được một boss đánh một mình, theo chữ trên gem: "cull" là chỉ nổ trên quái đã xuống dưới ngưỡng Cull, "corpse" là cần xác.
-- Unearth, Raise Zombie dùng được cả khi không có xác nên không nằm ở đây. nguồn: codex/skills.json
FUEL_ALONE = {
	LightningWarpPlayer = "cull", VileDisruptionPlayer = "cull", PowerSiphonPlayer = "cull", DetonateLivingPlayer = "cull",
	WyvernDevourPlayer = "corpse", ProfaneRitualPlayer = "corpse", DetonateDeadPlayer = "corpse", VolatileDeadPlayer = "corpse",
	CorpseCloudPlayer = "corpse", CorpsewadeCorpseCloudPlayer = "corpse", BitterDeadPlayer = "corpse",
}
