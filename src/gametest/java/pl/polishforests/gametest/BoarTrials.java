package pl.polishforests.gametest;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.DoublePlantBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.DoubleBlockHalf;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.Vec3;
import org.jspecify.annotations.Nullable;
import pl.polishforests.block.ModBlocks;
import pl.polishforests.entity.ModEntities;
import pl.polishforests.entity.base.PolishAnimal;

import pl.polishforests.entity.wildboar.BoarAggression;
import pl.polishforests.entity.wildboar.BoarAttack;
import pl.polishforests.entity.wildboar.BoarRooting;
import pl.polishforests.entity.wildboar.WarnCharge;
import pl.polishforests.entity.wildboar.WildBoar;
import pl.polishforests.season.SubSeason;

/**
 * The behaviour trials of the wild boar in the fauna game test (step FA3, docs/04-pionowy-wycinek.md "Projekt FA3"),
 * numbers only (G.36).
 *
 * <ol>
 * <li><b>Sounders and activity</b> ({@link #sounders}, sampled with the roe deer of the activity trial of
 * {@link FaunaTrials}): {@value #SOUNDERS} sounders (a leading sow, two sows, two young) and {@value #LONE} lone males
 * 16-40 blocks around the player; at dawn, noon, dusk and midnight the share of active boars (feeding, rooting, moving)
 * must be at least {@value #ACTIVITY_MARGIN} higher at night than at noon, and over all samples at least
 * {@value #COHESION} of the members of the sounders must be within {@value #COHESION_RADIUS} blocks of their leader.
 * <li><b>Rooting</b> ({@link #rooting}): {@value #ROOTERS} boars at night at the grassiest rooting place near the census
 * place, {@value #ROOTING_TICKS} ticks each with the game rule {@code polishforests:boar_rooting} off and with vanilla's
 * {@code mob_griefing} off, then with both on until they rooted (at most twice as long): no patch anywhere and no new
 * coarse or rooted dirt within {@value #SCAN} blocks in the first two; in the last at least one patch of the trial boars,
 * its blocks coarse or rooted dirt, no half of a double plant left over it.
 * <li><b>Warning</b> ({@link #warning}): in late spring a sow with two young at her feet, 14 blocks from a visible survival
 * player who walks up to her (where she is then) to {@value #APPROACH_TO} blocks, stopping when she warns; the sow must warn
 * (a charge), come no closer than 1 block, and the player loses no health.
 * <li><b>MSPT</b> ({@link #mspt}): 40 boars (the roe deer removed), the server ticks of the animals timed: at most
 * {@value FaunaTrials#MSPT_BUDGET} ms per boar and tick (report only with {@code -PtimingsReportOnly}).
 * <li><b>Aggression</b> ({@link #aggression}; track HG, step FA-A of 1.1, {@code -Psites=aggression} alone; from step H2 on
 * a flat plot the test builds at the place, {@link #flatPlot}): on Normal, a
 * survival player without regeneration and fall damage; (1) the warning above (no loss of health); (2) a lone male
 * {@value #PROVOKE_FROM} blocks away hit by the player: at least one attack, 1-2 strikes, a loss of health, then the flight;
 * (3) a young one of a sounder hit: a grown sow defends it (1 to {@value BoarAggression#DEFENDERS} attacks of one strike
 * each, a loss of health, then the flight), and the strikes planned in the tick of the hit ({@link #plans}, none for a sow
 * hurt by the player's thorns); a provocation that cannot start is dropped for good ({@link #dropped}); a lone male runs
 * around a trench and a strip of magma in front of the player ({@link #strip}) and goes under leaves one block above mossy
 * ground ({@link #lowLeaves}); (4) the lone male on Peaceful and (5) with
 * {@code polishforests:boar_aggression} off: no attack, no strike, no loss; (6) a warned player who then steps up to
 * {@value #CHARGE_STEP} blocks of the sow: no loss during the warning, then exactly one real charge with one strike of
 * hers, a loss of health, then the flight.
 * </ol>
 */
final class BoarTrials {
	static final int SOUNDERS = 3;
	static final int LONE = 2;
	static final double ACTIVITY_MARGIN = 0.2;
	static final double COHESION = 0.8;
	static final int COHESION_RADIUS = 16;
	static final int ROOTERS = 6;
	static final int ROOTING_TICKS = 1200;
	static final int SCAN = 32;
	/** The search radius and the counting radius (blocks) of the place of the rooting trial. */
	static final int SPOT_SEARCH = 48;
	static final int SPOT_RADIUS = 4;
	/** How close (blocks) the player of the warning trial walks up to the sow, and his step (blocks per 10 ticks). */
	static final double APPROACH_TO = 5;
	static final double STEP = 1.5;
	private static final boolean REPORT_ONLY = Boolean.getBoolean("polishforests.timings.reportOnly");
	/** Step FA-A of 1.1: the distance (blocks) of the provoked boars from the player and the ticks they are watched after the hit. */
	static final int PROVOKE_FROM = 5;
	static final int PROVOKE_TICKS = 300;
	/** The sounders hit one after another for the planned strikes ({@link #plans}). */
	static final int PLANS = 8;
	/**
	 * The strip of bad ground in front of the player ({@link #strip}): its width towards the boar and half of its length
	 * (blocks). The boar starts right behind it, so within {@link BoarAggression#RUSH}: a boar that starts farther off walks
	 * a path around the strip which never comes within that distance, and the trial proves nothing.
	 */
	static final int STRIP_WIDE = 2;
	static final int STRIP_HALF = 3;
	/** The wall of leaves in front of the player ({@link #lowLeaves}): its nearest column, its thickness and half of its length (blocks). */
	static final int WALL_FROM = 5;
	static final int WALL_THICK = 2;
	static final int WALL_HALF = 8;
	/** Step FA-A of 1.1: how close (blocks) the warned player steps up to the sow for her real charge. */
	static final double CHARGE_STEP = 1.5;
	/**
	 * Step H2 of track HG (1.1, DP-268): the half side (blocks) of the flat plot of the aggression trials around the place:
	 * the sow of the warning and of the real charge stands 14 blocks off on any side, the provoked boars 5.
	 */
	static final int PLOT_HALF = 22;
	/** Blocks cleared above the plot's ground at least (more where a tree stands higher). */
	static final int PLOT_CLEAR = 8;

	private final ClientGameTestContext context;
	private final FaunaCensus census;
	/** Samples of the cohesion: members within the radius of their leader, and members. */
	private int membersNear;
	private int members;

	BoarTrials(ClientGameTestContext context, FaunaCensus census) {
		this.context = context;
		this.census = census;
	}

	// ------------------------------------------------------------------ sounders, activity and cohesion

	/** Places the sounders and the lone males around the player (the activity trial samples them with the roe deer). */
	List<WildBoar> sounders(TestSingleplayerContext sp) {
		membersNear = 0;
		members = 0;
		return sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			ServerPlayer p = level.players().getFirst();
			List<WildBoar> out = new ArrayList<>();
			for (int g = 0; g < SOUNDERS + LONE; g++) {
				double angle = Math.PI * 2 * (g + 0.5) / (SOUNDERS + LONE);
				double d = 18 + 20 * ((g * 3) % (SOUNDERS + LONE)) / (double) (SOUNDERS + LONE);
				int cx = (int) Math.floor(p.getX() + Math.cos(angle) * d);
				int cz = (int) Math.floor(p.getZ() + Math.sin(angle) * d);
				if (g >= SOUNDERS) {
					WildBoar male = create(level, cx, cz);
					male.becomeSolitary();
					level.addFreshEntity(male);
					out.add(male);
					continue;
				}
				WildBoar leader = create(level, cx, cz);
				leader.becomeHerdLeader();
				leader.becomeMother();
				level.addFreshEntity(leader);
				out.add(leader);
				for (int i = 1; i < 5; i++) {
					WildBoar b = create(level, cx + i, cz + i % 2);
					b.followLeader(leader);
					if (i <= 2) {
						b.becomeMember();
					} else {
						b.setBaby(true);
						b.setMother(leader);
					}
					level.addFreshEntity(b);
					out.add(b);
				}
			}
			return out;
		});
	}

	private static WildBoar create(ServerLevel level, int x, int z) {
		Vec3 at = FaunaCensus.trialSpot(level, ModEntities.wildBoar(), x, z);
		WildBoar b = ModEntities.wildBoar().create(level, EntitySpawnReason.COMMAND);
		b.snapTo(at.x, at.y, at.z, level.getRandom().nextFloat() * 360, 0);
		b.finalizeSpawn(level, level.getCurrentDifficultyAt(b.blockPosition()), EntitySpawnReason.COMMAND, null);
		return b;
	}

	/** The share of the live boars active (feeding, rooting, moving or fleeing), and counts the cohesion of the sounders. */
	double sample(ServerLevel level, List<WildBoar> boars) {
		int n = 0;
		int active = 0;
		for (WildBoar b : boars) {
			if (!b.isAlive()) {
				continue;
			}
			n++;
			active += switch (b.state()) {
				case GRAZING, ROOTING, MOVING, FLEEING -> 1;
				default -> 0;
			};
			PolishAnimal<?> leader = b.leader();
			if (!b.isHerdLeader()) {
				members++;
				if (leader != null && b.distanceTo(leader) <= COHESION_RADIUS) {
					membersNear++;
				}
			}
		}
		return active / (double) Math.max(1, n);
	}

	/** The verdict of the activity (active shares at dawn, noon, dusk, night) and the cohesion. */
	void verdict(String label, double[] active, List<WildBoar> boars, TestSingleplayerContext sp) {
		String groups = sp.getServer().computeOnServer(s -> groups(boars));
		double cohesion = membersNear / (double) Math.max(1, members);
		boolean activityOk = active[3] >= active[1] + ACTIVITY_MARGIN && active[2] >= active[1];
		census.line("%s wild boar activity (active share): dawn %.2f, noon %.2f, dusk %.2f, night %.2f; %s; sounders %s; members within %d"
				+ " blocks of their leader %.2f (%d of %d samples, at least %.2f)", label, active[0], active[1], active[2], active[3],
				activityOk ? "nocturnal" : "NOT nocturnal", groups, COHESION_RADIUS, cohesion, membersNear, members, COHESION);
		if (!activityOk) {
			census.fail("%s wild boar activity: night %.2f not %.2f above noon %.2f, or dusk %.2f below noon", label, active[3], ACTIVITY_MARGIN,
					active[1], active[2]);
		}
		if (cohesion < COHESION) {
			census.fail("%s wild boar sounders: %.2f of the members within %d blocks of their leader (at least %.2f)", label, cohesion,
					COHESION_RADIUS, COHESION);
		}
	}

	/** The groups of the trial boars by leader: sizes, and whether a lone male leads itself. */
	private static String groups(List<WildBoar> boars) {
		Map<UUID, Integer> sizes = new HashMap<>();
		int loneMales = 0;
		for (WildBoar b : boars) {
			if (b.isAlive()) {
				sizes.merge(b.herdId(), 1, Integer::sum);
				if (b.isMale() && !b.isBaby() && b.isHerdLeader() && b.herdSize() == 1) {
					loneMales++;
				}
			}
		}
		return sizes.values().stream().sorted().toList() + ", lone males " + loneMales;
	}

	// ------------------------------------------------------------------ rooting

	void rooting(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		// The boars root grass blocks only: the trial takes the grassiest rooting place near the census place (the forest
		// floor of the mod is mostly litter and coarse dirt, and a place with little grass gave no patch, FA3 stage 2), and
		// the player stands 24 blocks off it (an invisible player still makes a boar within about 9 blocks stand and watch).
		int[] spot = sp.getServer().computeOnServer(s -> grassiestSpot(s.overworld(), x, z));
		int sx = spot[0];
		int sz = spot[1];
		FaunaCensus.teleport(sp, sx + 24, sz);
		context.waitTicks(100);
		census.line("%s wild boar rooting place: %d %d, %d of %d columns around it with grass a boar can root", label, sx, sz, spot[2],
				(2 * SPOT_RADIUS + 1) * (2 * SPOT_RADIUS + 1));
		String[][] phases = {{"boar_rooting off", "gamerule polishforests:boar_rooting false", "gamerule mob_griefing true"},
				{"mob_griefing off", "gamerule polishforests:boar_rooting true", "gamerule mob_griefing false"},
				{"both on", "gamerule polishforests:boar_rooting true", "gamerule mob_griefing true"}};
		for (String[] phase : phases) {
			boolean on = phase[0].equals("both on");
			sp.getServer().runCommand(phase[1]);
			sp.getServer().runCommand(phase[2]);
			SeasonDates.setTimeOfDay(sp, 18_000, label);
			int dirtBefore = sp.getServer().computeOnServer(s -> dirt(s.overworld(), sx, sz));
			long patches0 = BoarRooting.PATCHES.sum();
			long blocks0 = BoarRooting.BLOCKS.sum();
			long refused0 = BoarRooting.REFUSED.sum();
			long bare0 = BoarRooting.BARE.sum();
			List<WildBoar> boars = sp.getServer().computeOnServer(s -> {
				ServerLevel level = s.overworld();
				List<WildBoar> out = new ArrayList<>();
				for (int i = 0; i < ROOTERS; i++) {
					double angle = Math.PI * 2 * i / ROOTERS;
					WildBoar b = create(level, sx + (int) Math.round(Math.cos(angle) * 4), sz + (int) Math.round(Math.sin(angle) * 4));
					b.setMale(true);
					level.addFreshEntity(b);
					out.add(b);
				}
				return out;
			});
			// Off: the full phase (nothing may change). On: until the trial boars rooted a patch, at most twice as long.
			int limit = on ? 2 * ROOTING_TICKS : ROOTING_TICKS;
			int waited = 0;
			while (waited < limit) {
				context.waitTicks(100);
				waited += 100;
				if (on && sp.getServer().computeOnServer(s -> boars.stream().mapToInt(WildBoar::rootedPatches).sum()) > 0) {
					break;
				}
			}
			int dirtAfter = sp.getServer().computeOnServer(s -> dirt(s.overworld(), sx, sz));
			long patches = BoarRooting.PATCHES.sum() - patches0;
			long blocks = BoarRooting.BLOCKS.sum() - blocks0;
			long refused = BoarRooting.REFUSED.sum() - refused0;
			long bare = BoarRooting.BARE.sum() - bare0;
			// The patches of the trial boars: their blocks must now be coarse or rooted dirt with no half of a double plant above.
			int[] own = sp.getServer().computeOnServer(s -> ownPatches(s.overworld(), boars));
			census.line("%s wild boar rooting, %s: %d boars for %d ticks at night: patches %d (%d blocks; of the trial boars %d, %d blocks"
					+ " now dirt, %d not, %d half plants), refused %d, no grass %d; coarse and rooted dirt within %d blocks %d before, %d after",
					label, phase[0], ROOTERS, waited, patches, blocks, own[0], own[1], own[2], own[3], refused, bare, SCAN, dirtBefore, dirtAfter);
			if (on && (own[0] < 1 || own[2] > 0 || own[3] > 0)) {
				census.fail("%s wild boar rooting with both rules on: %d patches of the trial boars in %d ticks (at least 1), %d blocks not"
						+ " dirt, %d half plants", label, own[0], waited, own[2], own[3]);
			}
			if (!on && (patches > 0 || blocks > 0 || dirtAfter > dirtBefore)) {
				census.fail("%s wild boar rooting with %s: %d patches, dirt %d -> %d (expected none)", label, phase[0], patches, dirtBefore,
						dirtAfter);
			}
			sp.getServer().runOnServer(s -> boars.forEach(Entity::discard));
		}
		sp.getServer().runCommand("gamerule mob_griefing true");
		sp.getServer().runCommand("gamerule polishforests:boar_rooting true");
	}

	/**
	 * The place of the rooting trial: of the columns within {@value #SPOT_SEARCH} blocks (every 4th) where a boar roots, the
	 * one with the most columns within {@value #SPOT_RADIUS} blocks that have grass a boar can root; {x, z, count}.
	 */
	private static int[] grassiestSpot(ServerLevel level, int x, int z) {
		int[] best = {x, z, -1};
		for (int dx = -SPOT_SEARCH; dx <= SPOT_SEARCH; dx += 4) {
			for (int dz = -SPOT_SEARCH; dz <= SPOT_SEARCH; dz += 4) {
				int cx = x + dx;
				int cz = z + dz;
				level.getChunk(cx >> 4, cz >> 4);
				BlockPos feet = new BlockPos(cx, level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, cx, cz), cz);
				if (!BoarRooting.rootsAt(level, feet)) {
					continue;
				}
				int n = 0;
				for (int ox = -SPOT_RADIUS; ox <= SPOT_RADIUS; ox++) {
					for (int oz = -SPOT_RADIUS; oz <= SPOT_RADIUS; oz++) {
						int px = cx + ox;
						int pz = cz + oz;
						level.getChunk(px >> 4, pz >> 4);
						int py = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, px, pz);
						if (BoarRooting.grassAt(level, new BlockPos(px, py, pz))) {
							n++;
						}
					}
				}
				if (n > best[2]) {
					best = new int[] {cx, cz, n};
				}
			}
		}
		return best;
	}

	/**
	 * The patches of the trial boars: {patches, blocks of their last patches that are coarse or rooted dirt, blocks that are
	 * not, halves of a double plant left without their other half above them}.
	 */
	private static int[] ownPatches(ServerLevel level, List<WildBoar> boars) {
		int[] out = new int[4];
		for (WildBoar b : boars) {
			out[0] += b.rootedPatches();
			for (BlockPos ground : b.lastPatch()) {
				BlockState st = level.getBlockState(ground);
				if (st.is(Blocks.COARSE_DIRT) || st.is(Blocks.ROOTED_DIRT)) {
					out[1]++;
				} else {
					out[2]++;
				}
				for (int dy = 1; dy <= 2; dy++) {
					BlockPos at = ground.above(dy);
					BlockState plant = level.getBlockState(at);
					if (plant.getBlock() instanceof DoublePlantBlock && plant.hasProperty(DoublePlantBlock.HALF)) {
						BlockPos other = plant.getValue(DoublePlantBlock.HALF) == DoubleBlockHalf.UPPER ? at.below() : at.above();
						if (!level.getBlockState(other).is(plant.getBlock())) {
							out[3]++;
						}
					}
				}
			}
		}
		return out;
	}

	/** Coarse and rooted dirt at the top of the columns within {@value #SCAN} blocks. */
	private static int dirt(ServerLevel level, int x, int z) {
		int n = 0;
		for (int dx = -SCAN; dx <= SCAN; dx++) {
			for (int dz = -SCAN; dz <= SCAN; dz++) {
				int cx = x + dx;
				int cz = z + dz;
				if (!level.hasChunk(cx >> 4, cz >> 4)) {
					continue;
				}
				int y = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, cx, cz);
				for (int dy = -2; dy <= 0; dy++) {
					BlockState st = level.getBlockState(new BlockPos(cx, y + dy, cz));
					if (st.is(Blocks.COARSE_DIRT) || st.is(Blocks.ROOTED_DIRT)) {
						n++;
					}
				}
			}
		}
		return n;
	}

	// ------------------------------------------------------------------ warning of a sow with young

	void warning(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		SeasonDates.set(sp, SubSeason.LATE_SPRING, 0, label);
		SeasonDates.setTimeOfDay(sp, 6_000, label);
		int[] side = sp.getServer().computeOnServer(s -> FaunaCensus.openSide(s.overworld(), x, z));
		long warnings0 = WarnCharge.WARNINGS.sum();
		WildBoar sow = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			WildBoar mother = create(level, x + side[0] * 14, z + side[1] * 14);
			mother.becomeHerdLeader();
			mother.becomeMother();
			level.addFreshEntity(mother);
			// The young at her feet (a place of their own could be up to 16 blocks off hers, beyond what keeps her holding).
			for (int i = 0; i < 2; i++) {
				WildBoar young = create(level, x + side[0] * 14, z + side[1] * 14);
				young.snapTo(mother.getX() + (i == 0 ? 0.7 : -0.7), mother.getY(), mother.getZ() + 0.4, young.getYRot(), 0);
				young.setBaby(true);
				young.setMother(mother);
				young.followLeader(mother);
				level.addFreshEntity(young);
			}
			return mother;
		});
		// Her calendar and her young: the sow holds her ground once she knows the sub-season (every 100 ticks) and sees her
		// young near (every 20 ticks); waited for, at most 400 ticks.
		boolean holds = false;
		for (int t = 0; t < 400 && !holds; t += 20) {
			context.waitTicks(20);
			holds = sp.getServer().computeOnServer(s -> sow.holdsGround());
		}
		String state = sp.getServer().computeOnServer(s -> sow.warnState());
		// Step FA4: without fall damage, so the health shows only harm from the sow (the teleport steps follow the top of
		// MOTION_BLOCKING_NO_LEAVES, which may be a branch: the FA4 census saw 20.0 -> 15.9 from a drop of about 7 blocks).
		for (String c : new String[] {"gamemode survival @a", "effect clear @a minecraft:invisibility", "gamerule fall_damage false"}) {
			sp.getServer().runCommand(c);
		}
		float health0 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		long attacks0 = BoarAttack.ATTACKS.sum();
		long swings0 = BoarAttack.SWINGS.sum();
		double minDist = Double.MAX_VALUE;
		double minWarning = Double.MAX_VALUE;
		double startDist = sp.getServer().computeOnServer(s -> (double) sow.distanceTo(s.overworld().players().getFirst()));
		// The player walks up to the sow where she is now (she may have gone to her bed meanwhile), 1.5 blocks every 10 ticks,
		// until 5 blocks from her or until she warns; then he stands (one who walked on into the charge could come closer
		// than the charge stops).
		for (int step = 0; step < 40; step++) {
			boolean warned = WarnCharge.WARNINGS.sum() > warnings0;
			double[] move = sp.getServer().computeOnServer(s -> {
				ServerPlayer p = s.overworld().players().getFirst();
				Vec3 to = new Vec3(sow.getX() - p.getX(), 0, sow.getZ() - p.getZ());
				double d = to.length();
				if (d <= APPROACH_TO + STEP || !sow.isAlive()) {
					return null;
				}
				Vec3 at = p.position().add(to.scale(STEP / d));
				return freeColumn(s.overworld(), at.x, at.z);
			});
			if (move != null && !warned) {
				sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @a %.2f %.0f %.2f", move[0], move[1], move[2]));
			}
			for (int t = 0; t < 10; t += 2) {
				context.waitTicks(2);
				double[] d = sp.getServer().computeOnServer(s -> sow.isAlive() ? new double[] {sow.distanceTo(s.overworld().players().getFirst()),
						sow.isWarning() ? 1 : 0} : new double[] {Double.MAX_VALUE, 0});
				minDist = Math.min(minDist, d[0]);
				if (d[1] > 0) {
					minWarning = Math.min(minWarning, d[0]);
				}
			}
		}
		float health1 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		// Step FA-A of 1.1: harm from the boar, not from the place (with natural regeneration off, a bramble or a sweet berry
		// bush the steps of the player end in shows as a loss: the eighth FA-A census saw 20.0 -> 19.0 without a boar's swing).
		String lastHarm = sp.getServer().computeOnServer(s -> {
			net.minecraft.world.damagesource.DamageSource d = s.overworld().players().getFirst().getLastDamageSource();
			return d == null ? "none" : d.getMsgId() + (d.getEntity() != null ? " by " + d.getEntity().getType().toShortString() : "");
		});
		boolean boarHarm = lastHarm.contains("wild_boar") || BoarAttack.SWINGS.sum() > swings0;
		long boarAttacks = BoarAttack.ATTACKS.sum() - attacks0;
		sp.getServer().runCommand("gamerule fall_damage true");
		long warnings = WarnCharge.WARNINGS.sum() - warnings0;
		census.line("%s wild boar warning: sow holding her ground %s (%s), player from %.1f blocks to %.0f; warnings %d, closest %.2f blocks"
				+ " (in the warning %.2f); player health %.1f -> %.1f (last harm %s), boar attacks %d", label, holds, state, startDist,
				APPROACH_TO, warnings, minDist, minWarning, health0, health1, lastHarm, boarAttacks);
		if (warnings < 1 || minDist < 1.0 || health1 < health0 && boarHarm || boarAttacks > 0) {
			census.fail("%s wild boar warning: warnings %d, closest %.2f (at least 1), health %.1f -> %.1f (no loss from a boar: %s), boar"
					+ " attacks %d (none)", label, warnings, minDist, health0, health1, lastHarm, boarAttacks);
		}
		for (String c : new String[] {"gamemode creative @a", "effect give @a minecraft:invisibility infinite 0 true"}) {
			sp.getServer().runCommand(c);
		}
		sp.getServer().runOnServer(s -> {
			List<Entity> trial = new ArrayList<>(s.overworld().getEntities(ModEntities.wildBoar(), e -> e == sow || sow.getUUID().equals(
					e.motherId())));
			trial.forEach(Entity::discard);
		});
		SeasonDates.set(sp, SubSeason.MID_SUMMER, 0, label);
	}

	// ------------------------------------------------------------------ aggression (track HG, step FA-A of 1.1)

	/** The aggression trials at one place (see the class comment); the world is left on Easy, creative and invisible. */
	void aggression(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		// Step H2 (DP-268): the trials on a flat plot of their own (the INT runs of batch Q3 failed on the uneven ground of the
		// place: the player 1 or 3-4 blocks above the boars, a sow fleeing before her stand).
		int plotY = sp.getServer().computeOnServer(s -> flatPlot(s.overworld(), x, z));
		census.line("%s wild boar aggression: flat trial plot of %d x %d columns at %d %d, ground at %d", label, 2 * PLOT_HALF + 1,
				2 * PLOT_HALF + 1, x, z, plotY);
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(40);
		SeasonDates.setTimeOfDay(sp, 6_000, label);
		sp.getServer().runOnServer(s -> new ArrayList<>(s.overworld().getEntities(ModEntities.wildBoar(), Entity::isAlive))
				.forEach(Entity::discard));
		int[] side = sp.getServer().computeOnServer(s -> FaunaCensus.openSide(s.overworld(), x, z));
		for (String c : new String[] {"difficulty normal", "gamerule natural_health_regeneration false", "gamerule polishforests:boar_aggression true"}) {
			sp.getServer().runCommand(c);
		}
		census.line("%s wild boar aggression: rule polishforests:boar_aggression default on, damage %.1f on Normal, open side %d,%d", label,
				BoarAggression.ATTACK_DAMAGE, side[0], side[1]);
		// (1) The warning of a sow with young on Normal: still no loss of health (the trial of FA3).
		warning(sp, label + " (Normal)", x, z);
		SeasonDates.set(sp, SubSeason.MID_SUMMER, 0, label);
		// (2) A provoked lone male, (3) a hit young one of a sounder.
		provoked(sp, label, x, z, side, "lone male, Normal", false, true);
		provoked(sp, label, x, z, side, "young of a sounder, Normal", true, true);
		plans(sp, label, x, z, side);
		dropped(sp, label, x, z, side);
		strip(sp, label, x, z, plotY, "a trench", Blocks.AIR.defaultBlockState(), 3);
		strip(sp, label, x, z, plotY, "magma", Blocks.MAGMA_BLOCK.defaultBlockState(), 1);
		lowLeaves(sp, label, x, z, plotY);
		// (4) Peaceful, (5) the game rule off: no attack at all.
		sp.getServer().runCommand("difficulty peaceful");
		provoked(sp, label, x, z, side, "lone male, Peaceful", false, false);
		sp.getServer().runCommand("difficulty normal");
		sp.getServer().runCommand("gamerule polishforests:boar_aggression false");
		provoked(sp, label, x, z, side, "lone male, rule off", false, false);
		sp.getServer().runCommand("gamerule polishforests:boar_aggression true");
		// (6) The real charge of a warned sow.
		charge(sp, label, x, z, side);
		for (String c : new String[] {"gamemode creative @a", "effect give @a minecraft:invisibility infinite 0 true", "gamerule fall_damage true",
				"gamerule natural_health_regeneration true", "difficulty easy"}) {
			sp.getServer().runCommand(c);
		}
		SeasonDates.set(sp, SubSeason.MID_SUMMER, 0, label);
	}

	/**
	 * Step H2 of track HG (1.1, DP-268): levels the ground of the aggression trials, built by the test in its own world (the
	 * generation of the world is not changed): the columns within {@value #PLOT_HALF} blocks of (x, z) get grass at the
	 * height of the place's ground ({@link #groundY}) over three blocks of dirt, and nothing above it (trees, plants, rocks
	 * and deadwood cleared up to the top of the column, at least {@value #PLOT_CLEAR} blocks). Returns the feet height.
	 */
	static int flatPlot(ServerLevel level, int x, int z) {
		for (int cx = (x - PLOT_HALF) >> 4; cx <= (x + PLOT_HALF) >> 4; cx++) {
			for (int cz = (z - PLOT_HALF) >> 4; cz <= (z + PLOT_HALF) >> 4; cz++) {
				level.getChunk(cx, cz);
			}
		}
		int y0 = groundY(level, x, z);
		BlockState air = Blocks.AIR.defaultBlockState();
		BlockState grass = Blocks.GRASS_BLOCK.defaultBlockState();
		BlockState dirt = Blocks.DIRT.defaultBlockState();
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int dx = -PLOT_HALF; dx <= PLOT_HALF; dx++) {
			for (int dz = -PLOT_HALF; dz <= PLOT_HALF; dz++) {
				int top = Math.max(y0 + PLOT_CLEAR, level.getHeight(Heightmap.Types.MOTION_BLOCKING, x + dx, z + dz));
				for (int y = y0 - 4; y < top; y++) {
					BlockState b = y >= y0 ? air : y == y0 - 1 ? grass : dirt;
					p.set(x + dx, y, z + dz);
					if (level.getBlockState(p) != b) {
						level.setBlock(p, b, 2);
					}
				}
			}
		}
		return y0;
	}

	/** A visible survival player without fall damage at full health. */
	private static void survival(TestSingleplayerContext sp) {
		for (String c : new String[] {"gamemode survival @a", "effect clear @a minecraft:invisibility", "gamerule fall_damage false"}) {
			sp.getServer().runCommand(c);
		}
		sp.getServer().runOnServer(s -> {
			ServerPlayer p = s.overworld().players().getFirst();
			p.setHealth(p.getMaxHealth());
		});
	}

	/**
	 * One provocation: a lone male (or a sounder of two sows and two young) {@value #PROVOKE_FROM} blocks from the standing
	 * player; after 40 ticks (in which it may flee from him, as in 1.0) the trial boars are put back where they were placed and
	 * the player hits the male (or the first young one); watched for {@value #PROVOKE_TICKS} ticks or until a trial
	 * boar flees after the attacks ended.
	 */
	private void provoked(TestSingleplayerContext sp, String label, int x, int z, int[] side, String what, boolean sounder, boolean harm) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(20);
		// The player on the ground where a boar could stand (the column of the place may be a stump, a rock or a fallen trunk,
		// which a boar cannot climb: the second FA-A census saw a boar stop 3.9 blocks short of a player standing up there).
		Vec3 stand = sp.getServer().computeOnServer(s -> FaunaCensus.trialSpot(s.overworld(), ModEntities.wildBoar(), x, z));
		sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @a %.2f %.2f %.2f", stand.x, stand.y, stand.z));
		context.waitTicks(20);
		survival(sp);
		long attacks0 = BoarAttack.ATTACKS.sum();
		long strikes0 = BoarAttack.STRIKES.sum();
		long swings0 = BoarAttack.SWINGS.sum();
		List<WildBoar> trial = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			// Batch Q3 (INT, stage 2): the boars on ground the player's own ground leads to (the INT runs saw the sounder 4
			// blocks below the player, out of reach, at the place of the open side).
			int[] b0 = walkableFrom(level, stand, side, PROVOKE_FROM);
			int bx = b0[0];
			int bz = b0[1];
			List<WildBoar> out = new ArrayList<>();
			WildBoar first = create(level, bx, bz);
			if (!sounder) {
				first.becomeSolitary();
				level.addFreshEntity(first);
				out.add(first);
				return out;
			}
			return smallSounder(level, first, bx, bz);
		});
		List<Vec3> placed = sp.getServer().computeOnServer(s -> trial.stream().map(Entity::position).toList());
		context.waitTicks(40);
		float health0 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		boolean hit = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			ServerPlayer p = level.players().getFirst();
			// A boar flees from a standing survival player (as in 1.0): the trial boars are put back where they were placed (on
			// the open side, on the ground as the player) and stopped, as if the player had stalked them, then one is hit.
			for (int i = 0; i < trial.size(); i++) {
				WildBoar b = trial.get(i);
				Vec3 at = placed.get(i);
				b.snapTo(at.x, at.y, at.z, b.getYRot(), 0);
				b.setDeltaMovement(Vec3.ZERO);
				b.getNavigation().stop();
			}
			// The player where the boars can reach him: the column of the place may be a rock or a bank above them (the fifth
			// FA-A census saw the player 4 blocks above a boar standing right under him).
			WildBoar runner = trial.stream().filter(b -> !b.isBaby()).findFirst().orElseThrow();
			Vec3 to = reachableSpot(level, runner, trial.getFirst().position(), new Vec3(p.getX(), p.getY(), p.getZ()));
			p.teleportTo(to.x, to.y, to.z);
			return trial.getFirst().hurtServer(level, level.damageSources().playerAttack(p), 1.0F);
		});
		boolean fled = false;
		int angryMax = 0;
		double closest = Double.MAX_VALUE;
		for (int t = 0; t < PROVOKE_TICKS && !fled; t += 2) {
			context.waitTicks(2);
			double[] st = sp.getServer().computeOnServer(s -> {
				ServerPlayer p = s.overworld().players().getFirst();
				int angry = 0;
				int fleeing = 0;
				double near = Double.MAX_VALUE;
				for (WildBoar b : trial) {
					if (!b.isAlive()) {
						continue;
					}
					angry += b.isAngry() ? 1 : 0;
					fleeing += !b.isBaby() && b.isFleeing() ? 1 : 0;
					if (!b.isBaby()) {
						near = Math.min(near, b.distanceTo(p));
					}
				}
				return new double[] {angry, fleeing, near};
			});
			angryMax = Math.max(angryMax, (int) st[0]);
			closest = Math.min(closest, st[2]);
			fled = BoarAttack.ATTACKS.sum() > attacks0 && st[0] == 0 && st[1] > 0;
			if (!harm && t >= 200) {
				break;
			}
		}
		float health1 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		long attacks = BoarAttack.ATTACKS.sum() - attacks0;
		long strikes = BoarAttack.STRIKES.sum() - strikes0;
		long swings = BoarAttack.SWINGS.sum() - swings0;
		String notes = sp.getServer().computeOnServer(s -> String.join("; ", trial.stream().filter(b -> !b.isBaby()).map(WildBoar::attackNote)
				.toList()));
		census.line("%s wild boar provoked (%s): hit %s, attacks %d (most at once %d), strikes %d (swings %d), closest grown boar %.2f blocks,"
				+ " fled after the attack %s; player health %.1f -> %.1f; attacks: %s", label, what, hit, attacks, angryMax, strikes, swings,
				closest, fled, health0, health1, notes);
		if (harm) {
			// A hit young one: one strike per defender (docs/00 I.52).
			long most = attacks * (sounder ? 1 : BoarAggression.MAX_STRIKES);
			if (!hit || attacks < 1 || attacks > BoarAggression.DEFENDERS || strikes < 1 || strikes > most || !(health1 < health0) || !fled) {
				census.fail("%s wild boar provoked (%s): attacks %d (1-%d), strikes %d (1-%d), health %.1f -> %.1f (a loss), fled %s", label,
						what, attacks, BoarAggression.DEFENDERS, strikes, most, health0, health1, fled);
			}
		} else if (!hit || attacks != 0 || strikes != 0 || health1 < health0) {
			census.fail("%s wild boar provoked (%s): attacks %d, strikes %d (both 0), health %.1f -> %.1f (no loss)", label, what, attacks,
					strikes, health0, health1);
		}
		sp.getServer().runOnServer(s -> trial.forEach(Entity::discard));
	}

	/** A sounder at the place: the leader {@code first} (added here), a second grown sow and two young; a young one first in the list. */
	private static List<WildBoar> smallSounder(ServerLevel level, WildBoar first, int bx, int bz) {
		List<WildBoar> out = new ArrayList<>();
		first.becomeHerdLeader();
		first.becomeMother();
		level.addFreshEntity(first);
		for (int i = 0; i < 3; i++) {
			WildBoar b = create(level, bx, bz);
			b.snapTo(first.getX() + (i - 1) * 0.8, first.getY(), first.getZ() + 0.6, b.getYRot(), 0);
			b.followLeader(first);
			if (i == 0) {
				b.becomeMember();
			} else {
				b.setBaby(true);
				b.setMother(first);
			}
			level.addFreshEntity(b);
			out.add(b);
		}
		out.add(first);
		out.add(0, out.remove(1));
		return out;
	}

	/**
	 * The strikes the boars plan, read in the tick of the hit (docs/00 I.52, DP-264): {@value #PLANS} sounders of two sows and
	 * two young, one after another at the same place, a young one of each hit by the player: both sows defend it, each with
	 * one strike. Then {@value #PLANS} more with a grown sow hit: 1 or 2 strikes each, and both occur. Then {@value #PLANS}
	 * more with a grown sow hurt by the thorns of the player's armor, as after her own strike: nobody attacks (DP-267).
	 */
	private void plans(TestSingleplayerContext sp, String label, int x, int z, int[] side) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(20);
		survival(sp);
		List<List<Integer>> planned = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			ServerPlayer p = level.players().getFirst();
			int[] at = walkableFrom(level, p.position(), side, PROVOKE_FROM);
			List<List<Integer>> out = List.of(new ArrayList<>(), new ArrayList<>(), new ArrayList<>());
			for (int i = 0; i < 3 * PLANS; i++) {
				List<WildBoar> sounder = smallSounder(level, create(level, at[0], at[1]), at[0], at[1]);
				List<Integer> plans = out.get(i / PLANS);
				WildBoar hit = i < PLANS ? sounder.getFirst() : sounder.getLast();
				if (!hit.hurtServer(level, i < 2 * PLANS ? level.damageSources().playerAttack(p) : level.damageSources().thorns(p), 1.0F)) {
					plans.add(-1);
				}
				sounder.stream().filter(WildBoar::isAngry).forEach(b -> plans.add(b.plannedStrikes()));
				sounder.forEach(Entity::discard);
			}
			return out;
		});
		List<Integer> ofYoung = planned.get(0);
		List<Integer> ofGrown = planned.get(1);
		List<Integer> ofThorns = planned.get(2);
		census.line("%s wild boar planned strikes: a young one of %d sounders hit: %d attack, strikes planned %s; a grown sow of %d hit: %d"
				+ " attack, strikes planned %s; a grown sow of %d hurt by thorns: %d attack", label, PLANS, ofYoung.size(), ofYoung, PLANS,
				ofGrown.size(), ofGrown, PLANS, ofThorns.size());
		if (!ofThorns.isEmpty()) {
			census.fail("%s wild boar planned strikes for a sow hurt by the player's thorns: %d attack (none, DP-267), strikes %s", label,
					ofThorns.size(), ofThorns);
		}
		if (ofYoung.size() != 2 * PLANS || ofYoung.stream().anyMatch(n -> n != 1)) {
			census.fail("%s wild boar planned strikes for a hit young one: %d attack (%d expected), strikes %s (1 each, docs/00 I.52)", label,
					ofYoung.size(), 2 * PLANS, ofYoung);
		}
		if (ofGrown.size() != 2 * PLANS || !ofGrown.contains(1) || !ofGrown.contains(2)
				|| ofGrown.stream().anyMatch(n -> n < 1 || n > BoarAggression.MAX_STRIKES)) {
			census.fail("%s wild boar planned strikes for a hit grown sow: %d attack (%d expected), strikes %s (1 or 2, both seen)", label,
					ofGrown.size(), 2 * PLANS, ofGrown);
		}
	}

	/**
	 * A provocation the boars cannot follow (DP-266): a grown sow hit by the player, and the game rule off before the attack
	 * starts. Both sows drop it like an attack that ended: no strikes left over, the flight, and a second hit within the
	 * cooldown (the rule on again) provokes nobody.
	 */
	private void dropped(TestSingleplayerContext sp, String label, int x, int z, int[] side) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(20);
		survival(sp);
		List<WildBoar> sounder = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			ServerPlayer p = level.players().getFirst();
			int[] at = walkableFrom(level, p.position(), side, PROVOKE_FROM);
			return smallSounder(level, create(level, at[0], at[1]), at[0], at[1]);
		});
		// The hit and the rule in one tick: the attack of the boars starts with their next tick.
		int first = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			sounder.getLast().hurtServer(level, level.damageSources().playerAttack(level.players().getFirst()), 1.0F);
			int angry = (int) sounder.stream().filter(WildBoar::isAngry).count();
			s.getCommands().performPrefixedCommand(s.createCommandSourceStack(), "gamerule polishforests:boar_aggression false");
			return angry;
		});
		context.waitTicks(30);
		int[] then = sp.getServer().computeOnServer(s -> new int[] {(int) sounder.stream().filter(WildBoar::isAngry).count(),
				sounder.stream().mapToInt(WildBoar::plannedStrikes).sum(),
				(int) sounder.stream().filter(b -> !b.isBaby() && b.isFleeing()).count()});
		sp.getServer().runCommand("gamerule polishforests:boar_aggression true");
		int[] again = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			boolean hurt = sounder.getLast().hurtServer(level, level.damageSources().playerAttack(level.players().getFirst()), 1.0F);
			int angry = (int) sounder.stream().filter(WildBoar::isAngry).count();
			sounder.forEach(Entity::discard);
			return new int[] {hurt ? 1 : 0, angry};
		});
		census.line("%s wild boar provocation dropped: %d angry at the hit, the rule off; 30 ticks later %d angry, %d strikes left over, %d"
				+ " fleeing; a second hit (%s): %d angry", label, first, then[0], then[1], then[2], again[0] == 1 ? "landed" : "missed", again[1]);
		if (first != 2 || then[0] != 0 || then[1] != 0 || then[2] != 2 || again[0] != 1 || again[1] != 0) {
			census.fail("%s wild boar provocation dropped: angry %d (2), then %d (0), strikes left over %d (0, DP-266), fleeing %d (2), second"
					+ " hit landed %d (1), angry %d (0)", label, first, then[0], then[1], then[2], again[0], again[1]);
		}
	}

	/**
	 * Bad ground between a boar and the player (DP-265): a strip {@value #STRIP_WIDE} blocks wide and twice
	 * {@value #STRIP_HALF} + 1 long right in front of him, {@code deep} blocks of {@code bad} instead of the ground. A lone
	 * male hit right behind the strip, so near that it runs straight at him over good ground, runs around it and strikes; the
	 * middle of its body is over the strip for at most two ticks (a turn at full speed), and it never falls in.
	 */
	private void strip(TestSingleplayerContext sp, String label, int x, int z, int y, String what, BlockState bad, int deep) {
		sp.getServer().runOnServer(s -> fillStrip(s.overworld(), x, y, z, bad, deep));
		sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @a %.1f %d %.1f", x + 0.5, y, z + 0.5));
		context.waitTicks(20);
		survival(sp);
		long strikes0 = BoarAttack.STRIKES.sum();
		WildBoar male = hitMale(sp, x + STRIP_WIDE + 1, y, z);
		int over = 0;
		double lowest = 0;
		boolean angry = true;
		int ticks = 0;
		for (; ticks < PROVOKE_TICKS && angry; ticks++) {
			context.waitTicks(1);
			double[] st = sp.getServer().computeOnServer(s -> {
				int dx = male.getBlockX() - x;
				boolean on = dx >= 1 && dx <= STRIP_WIDE && Math.abs(male.getBlockZ() - z) <= STRIP_HALF;
				return new double[] {on ? 1 : 0, male.getY() - y, male.isAngry() ? 1 : 0};
			});
			over += (int) st[0];
			lowest = Math.min(lowest, st[1]);
			angry = st[2] > 0;
		}
		long strikes = BoarAttack.STRIKES.sum() - strikes0;
		String note = sp.getServer().computeOnServer(s -> {
			String n = male.attackNote();
			male.discard();
			fillStrip(s.overworld(), x, y, z, null, 0);
			return n;
		});
		census.line("%s wild boar and %s in front of the player: strikes %d, over the strip in %d ticks, lowest %.1f, the attack over after %d"
				+ " ticks; %s", label, what, strikes, over, lowest, ticks, note);
		if (strikes < 1 || over > 2 || lowest < -0.6) {
			census.fail("%s wild boar and %s in front of the player: strikes %d (at least 1), over the strip in %d ticks (at most 2, DP-265),"
					+ " lowest %.1f (never in it); %s", label, what, strikes, over, lowest, note);
		}
	}

	/** A lone male in the middle of the column, hit by the player in the same tick. */
	private static WildBoar hitMale(TestSingleplayerContext sp, int x, int y, int z) {
		return sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			WildBoar b = create(level, x, z);
			b.snapTo(x + 0.5, y, z + 0.5, b.getYRot(), 0);
			b.becomeSolitary();
			level.addFreshEntity(b);
			b.hurtServer(level, level.damageSources().playerAttack(level.players().getFirst()), 1.0F);
			return b;
		});
	}

	/**
	 * Low leaves between a boar and the player (DP-294): a wall of leaves one block above the ground, {@value #WALL_THICK}
	 * blocks thick and twice {@value #WALL_HALF} + 1 long, over ground with moss carpets. One free block is enough for the
	 * navigation, so the way of a lone male hit behind the wall leads under it: it must come out on the player's side and
	 * strike. 0.95 blocks high, the boar stood before the carpets (a gap of 15/16 block) until its attack was over.
	 */
	private void lowLeaves(TestSingleplayerContext sp, String label, int x, int z, int y) {
		sp.getServer().runOnServer(s -> leafWall(s.overworld(), x, y, z, true));
		sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @a %.1f %d %.1f", x + 0.5, y, z + 0.5));
		context.waitTicks(20);
		survival(sp);
		long strikes0 = BoarAttack.STRIKES.sum();
		WildBoar male = hitMale(sp, x + WALL_FROM + WALL_THICK + 1, y, z);
		int under = 0;
		double nearest = Double.MAX_VALUE;
		boolean angry = true;
		int ticks = 0;
		for (; ticks < PROVOKE_TICKS && angry; ticks++) {
			context.waitTicks(1);
			double[] st = sp.getServer().computeOnServer(s -> {
				int dx = male.getBlockX() - x;
				boolean in = dx >= WALL_FROM && dx < WALL_FROM + WALL_THICK && Math.abs(male.getBlockZ() - z) <= WALL_HALF;
				return new double[] {in ? 1 : 0, male.getX() - x - 0.5, male.isAngry() ? 1 : 0};
			});
			under += (int) st[0];
			nearest = Math.min(nearest, st[1]);
			angry = st[2] > 0;
		}
		long strikes = BoarAttack.STRIKES.sum() - strikes0;
		String note = sp.getServer().computeOnServer(s -> {
			String n = male.attackNote();
			male.discard();
			leafWall(s.overworld(), x, y, z, false);
			return n;
		});
		census.line("%s wild boar and low leaves in front of the player: strikes %d, under the leaves in %d ticks, nearest to the player's"
				+ " column %.1f blocks (the wall from %d to %d), the attack over after %d ticks; %s", label, strikes, under, nearest, WALL_FROM,
				WALL_FROM + WALL_THICK, ticks, note);
		if (strikes < 1 || under == 0) {
			census.fail("%s wild boar and low leaves in front of the player: strikes %d (at least 1), under the leaves in %d ticks (at least 1,"
					+ " DP-294), nearest %.1f blocks; %s", label, strikes, under, nearest, note);
		}
	}

	/** The wall of {@link #lowLeaves}: carpets on the ground and two layers of leaves over them, or air again. */
	private static void leafWall(ServerLevel level, int x, int y, int z, boolean stands) {
		BlockState air = Blocks.AIR.defaultBlockState();
		BlockState leaves = Blocks.OAK_LEAVES.defaultBlockState().setValue(net.minecraft.world.level.block.LeavesBlock.PERSISTENT, true);
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int dx = WALL_FROM; dx < WALL_FROM + WALL_THICK; dx++) {
			for (int dz = -WALL_HALF; dz <= WALL_HALF; dz++) {
				for (int up = 2; up >= 0; up--) {
					BlockState part = up > 0 ? leaves : ModBlocks.forestMossCarpet().defaultBlockState();
					level.setBlock(p.set(x + dx, y + up, z + dz), stands ? part : air, 2);
				}
			}
		}
	}

	/** The strip of {@link #strip}: its upper {@code deep} blocks {@code bad}, or the ground of the flat plot again ({@code bad} null). */
	private static void fillStrip(ServerLevel level, int x, int y, int z, @Nullable BlockState bad, int deep) {
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int dx = 1; dx <= STRIP_WIDE; dx++) {
			for (int dz = -STRIP_HALF; dz <= STRIP_HALF; dz++) {
				for (int down = 1; down <= 3; down++) {
					BlockState ground = (down == 1 ? Blocks.GRASS_BLOCK : Blocks.DIRT).defaultBlockState();
					level.setBlock(p.set(x + dx, y - down, z + dz), bad != null && down <= deep ? bad : ground, 2);
				}
			}
		}
	}

	/**
	 * The real charge: a sow with two young at her feet 14 blocks off in late spring; once she holds her ground the player
	 * stands 7 blocks from her, she warns and stands; then he steps up to {@value #CHARGE_STEP} blocks of her. No loss of
	 * health until he steps up; then exactly one real charge, one strike of hers, a loss, and her flight.
	 */
	private void charge(TestSingleplayerContext sp, String label, int x, int z, int[] side) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(20);
		SeasonDates.set(sp, SubSeason.LATE_SPRING, 0, label);
		long warnings0 = WarnCharge.WARNINGS.sum();
		long charges0 = BoarAttack.CHARGES.sum();
		WildBoar sow = sp.getServer().computeOnServer(s -> {
			ServerLevel level = s.overworld();
			// Batch Q3 (INT, stage 2): the sow on ground the place's own ground leads to.
			int[] at = walkableFrom(level, new Vec3(x + 0.5, groundY(level, x, z), z + 0.5), side, 14);
			WildBoar mother = create(level, at[0], at[1]);
			mother.becomeHerdLeader();
			mother.becomeMother();
			level.addFreshEntity(mother);
			for (int i = 0; i < 2; i++) {
				WildBoar young = create(level, at[0], at[1]);
				young.snapTo(mother.getX() + (i == 0 ? 0.7 : -0.7), mother.getY(), mother.getZ() + 0.4, young.getYRot(), 0);
				young.setBaby(true);
				young.setMother(mother);
				young.followLeader(mother);
				level.addFreshEntity(young);
			}
			return mother;
		});
		boolean holds = false;
		for (int t = 0; t < 400 && !holds; t += 20) {
			context.waitTicks(20);
			holds = sp.getServer().computeOnServer(s -> sow.holdsGround());
		}
		// The player 7 blocks from her (within her warning distance), on his side, made a visible survival player in the same
		// tick: a survival player standing 14 blocks off for a tick may already make her flee (the sixth FA-A census saw her
		// 27 blocks off and no warning).
		sp.getServer().runCommand("gamerule fall_damage false");
		float health0 = 0;
		boolean standing = false;
		String missed = "";
		// Up to three placements: a sow whose young strayed (or who walks to her bed) does not hold her ground for a while.
		for (int tries = 0; tries < 3 && !standing; tries++) {
			double[] at7 = spotFrom(sp, sow, 7);
			sp.getServer().runOnServer(s -> {
				ServerPlayer p = s.overworld().players().getFirst();
				p.teleportTo(at7[0], at7[1], at7[2]);
				p.setGameMode(net.minecraft.world.level.GameType.SURVIVAL);
				p.removeEffect(net.minecraft.world.effect.MobEffects.INVISIBILITY);
				p.setHealth(p.getMaxHealth());
			});
			health0 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
			for (int t = 0; t < 120 && !standing; t += 2) {
				context.waitTicks(2);
				standing = sp.getServer().computeOnServer(s -> sow.standsWarning());
			}
			if (!standing) {
				missed += sp.getServer().computeOnServer(s -> String.format(java.util.Locale.ROOT, " [no stand: %.1f blocks, fleeing %s, %s]",
						sow.distanceTo(s.overworld().players().getFirst()), sow.isFleeing(), sow.warnState()));
			}
		}
		float healthWarned = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		double standDist = sp.getServer().computeOnServer(s -> (double) sow.distanceTo(s.overworld().players().getFirst()));
		stepTo(sp, sow, CHARGE_STEP);
		boolean fled = false;
		for (int t = 0; t < 200 && !fled; t += 2) {
			context.waitTicks(2);
			fled = sp.getServer().computeOnServer(s -> BoarAttack.CHARGES.sum() > charges0 && !sow.isAngry() && sow.isFleeing());
		}
		float health1 = sp.getServer().computeOnServer(s -> s.overworld().players().getFirst().getHealth());
		long warnings = WarnCharge.WARNINGS.sum() - warnings0;
		long charges = BoarAttack.CHARGES.sum() - charges0;
		int strikes = sp.getServer().computeOnServer(s -> sow.strikesDealt());
		String note = sp.getServer().computeOnServer(s -> sow.attackNote());
		census.line("%s wild boar real charge: holding %s, warnings %d, standing %s at %.2f blocks, health during the warning %.1f -> %.1f;"
				+ " stepped up to %.1f: charges %d, her strikes %d, fled %s, health %.1f -> %.1f; attack: %s%s", label, holds, warnings, standing,
				standDist, health0, healthWarned, CHARGE_STEP, charges, strikes, fled, healthWarned, health1, note, missed);
		if (warnings < 1 || !standing || healthWarned < health0 || charges != 1 || strikes != 1 || !(health1 < healthWarned) || !fled) {
			census.fail("%s wild boar real charge: warnings %d (at least 1), standing %s, health in the warning %.1f -> %.1f (no loss),"
					+ " charges %d and strikes %d (1 each), health %.1f -> %.1f (a loss), fled %s", label, warnings, standing, health0,
					healthWarned, charges, strikes, healthWarned, health1, fled);
		}
		sp.getServer().runOnServer(s -> {
			List<Entity> gone = new ArrayList<>(s.overworld().getEntities(ModEntities.wildBoar(), e -> e == sow || sow.getUUID().equals(
					e.motherId())));
			gone.forEach(Entity::discard);
		});
	}

	/**
	 * A place for the player {@value #PROVOKE_FROM} blocks (down to 4) from {@code near}, at the end of a straight line of
	 * ground from the boar on which no step is higher than 1 block (no trunk, rock or bank, no water); the first of 16
	 * directions from the player's side, else {@code fallback}.
	 */
	private static Vec3 reachableSpot(ServerLevel level, WildBoar boar, Vec3 near, Vec3 fallback) {
		double start = Math.atan2(fallback.z - near.z, fallback.x - near.x);
		for (int r = PROVOKE_FROM; r >= 4; r--) {
			for (int i = 0; i < 16; i++) {
				double a = start + (i % 2 == 0 ? 1 : -1) * ((i + 1) / 2) * Math.PI / 8;
				int last = (int) Math.floor(boar.getY() + 0.01);
				boolean walkable = true;
				int bx = 0;
				int bz = 0;
				for (int k = 1; k <= r && walkable; k++) {
					bx = (int) Math.floor(near.x + Math.cos(a) * k);
					bz = (int) Math.floor(near.z + Math.sin(a) * k);
					int y = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, bx, bz);
					walkable = Math.abs(y - last) <= 1 && level.getFluidState(new BlockPos(bx, y - 1, bz)).isEmpty()
							&& onGround(level, new BlockPos(bx, y, bz));
					last = y;
				}
				if (walkable) {
					return new Vec3(bx + 0.5, last, bz + 0.5);
				}
			}
		}
		return fallback;
	}

	/**
	 * Batch Q3 of the 1.1 plan (INT, stage 2): whether {@code feet} is a place on the ground: no trunk, root flare, log or
	 * leaves under it (the heightmap without leaves stands on the trunks of young trees, the branch piles and the stumps of
	 * step DR3; the INT runs saw the player 3-4 blocks above the sows) and nothing solid at the feet and the head (leaves of
	 * a low crown).
	 */
	private static boolean onGround(ServerLevel level, BlockPos feet) {
		net.minecraft.world.level.block.state.BlockState below = level.getBlockState(feet.below());
		if (wood(below) || below.getCollisionShape(level, feet.below()).isEmpty()) {
			return false;
		}
		return level.getBlockState(feet).getCollisionShape(level, feet).isEmpty()
				&& level.getBlockState(feet.above()).getCollisionShape(level, feet.above()).isEmpty();
	}

	/**
	 * Batch Q3 of the 1.1 plan (INT, stage 2), step H3 of track HG (DP-280): the feet height of the ground of column (x, z):
	 * down from the top of the heightmap without leaves past every trunk, root flare, log, leaf and block without a
	 * collision, however deep, to the first other block. (Until H3 it looked only 24 blocks down, and a tall trunk put the
	 * walking player of the warning on its top.) It stops at that block, so it never goes on into a cave under it; in the
	 * column of a trunk it is the foot of the trunk ({@link #freeColumn}). The top of the heightmap when there is no such block.
	 */
	static int groundY(ServerLevel level, int x, int z) {
		int top = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, x, z);
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int y = top; y > level.getMinY(); y--) {
			p.set(x, y - 1, z);
			BlockState below = level.getBlockState(p);
			if (!wood(below) && !below.getCollisionShape(level, p).isEmpty()) {
				return y;
			}
		}
		return top;
	}

	/** A block of a tree, standing or lying: a trunk, a root flare, a log or leaves. */
	private static boolean wood(BlockState state) {
		return state.getBlock() instanceof pl.polishforests.block.TrunkBlock || state.getBlock() instanceof pl.polishforests.block.RootFlareBlock
				|| state.is(net.minecraft.tags.BlockTags.LOGS) || state.is(net.minecraft.tags.BlockTags.LEAVES);
	}

	/**
	 * Step H3 (DP-280): the place on the ground at (x, z), or a block beside it when a trunk or a low crown stands in that
	 * column (the first of the four sides where the player fits); the column itself when none is free.
	 */
	private static double[] freeColumn(ServerLevel level, double x, double z) {
		for (int[] d : new int[][] {{0, 0}, {1, 0}, {-1, 0}, {0, 1}, {0, -1}}) {
			int bx = (int) Math.floor(x) + d[0];
			int bz = (int) Math.floor(z) + d[1];
			int y = groundY(level, bx, bz);
			if (onGround(level, new BlockPos(bx, y, bz))) {
				return new double[] {x + d[0], y, z + d[1]};
			}
		}
		return new double[] {x, groundY(level, (int) Math.floor(x), (int) Math.floor(z)), z};
	}

	/**
	 * Batch Q3 of the 1.1 plan (INT, stage 2): the column {@code dist} blocks (down to half of it) from {@code from} at the
	 * end of a straight line of ground on which no step is higher than 1 block ({@link #onGround}, no water), the first of
	 * 16 directions from the open side {@code side}; else the column {@code dist} blocks off on the open side.
	 */
	private static int[] walkableFrom(ServerLevel level, Vec3 from, int[] side, int dist) {
		double start = Math.atan2(side[1], side[0]);
		for (int r = dist; r >= Math.max(2, dist / 2); r--) {
			for (int i = 0; i < 16; i++) {
				double a = start + (i % 2 == 0 ? 1 : -1) * ((i + 1) / 2) * Math.PI / 8;
				int last = (int) Math.floor(from.y + 0.01);
				boolean walkable = true;
				int bx = 0;
				int bz = 0;
				for (int k = 1; k <= r && walkable; k++) {
					bx = (int) Math.floor(from.x + Math.cos(a) * k);
					bz = (int) Math.floor(from.z + Math.sin(a) * k);
					int y = level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, bx, bz);
					walkable = Math.abs(y - last) <= 1 && level.getFluidState(new BlockPos(bx, y - 1, bz)).isEmpty()
							&& onGround(level, new BlockPos(bx, y, bz));
					last = y;
				}
				if (walkable) {
					return new int[] {bx, bz};
				}
			}
		}
		return new int[] {(int) Math.floor(from.x) + side[0] * dist, (int) Math.floor(from.z) + side[1] * dist};
	}

	/** Teleports the player to {@code dist} blocks from a boar, on the player's side of it, on the ground. */
	private static void stepTo(TestSingleplayerContext sp, WildBoar boar, double dist) {
		double[] at = spotFrom(sp, boar, dist);
		sp.getServer().runCommand(String.format(java.util.Locale.ROOT, "tp @a %.2f %.0f %.2f", at[0], at[1], at[2]));
	}

	/** The place {@code dist} blocks from a boar, on the player's side of it, on the ground. */
	private static double[] spotFrom(TestSingleplayerContext sp, WildBoar boar, double dist) {
		return sp.getServer().computeOnServer(s -> {
			ServerPlayer p = s.overworld().players().getFirst();
			Vec3 away = new Vec3(p.getX() - boar.getX(), 0, p.getZ() - boar.getZ());
			Vec3 dir = away.lengthSqr() < 1.0E-6 ? new Vec3(1, 0, 0) : away.normalize();
			Vec3 to = boar.position().add(dir.scale(dist));
			return freeColumn(s.overworld(), to.x, to.z);
		});
	}

	// ------------------------------------------------------------------ MSPT

	void mspt(TestSingleplayerContext sp, String label, int x, int z) {
		FaunaCensus.teleport(sp, x, z);
		context.waitTicks(200);
		// Only boars tick in the timing: the roe deer around are removed.
		sp.getServer().runOnServer(s -> new ArrayList<>(s.overworld().getEntities(ModEntities.roeDeer(), Entity::isAlive))
				.forEach(Entity::discard));
		List<WildBoar> boars = new ArrayList<>();
		while (boars.size() < 40) {
			boars.addAll(sounders(sp));
		}
		List<WildBoar> extra = new ArrayList<>(boars.subList(40, boars.size()));
		sp.getServer().runOnServer(s -> extra.forEach(Entity::discard));
		context.waitTicks(200);
		sp.getServer().runOnServer(s -> PolishAnimal.setTiming(true));
		context.waitTicks(FaunaTrials.MSPT_TICKS);
		double[] t = sp.getServer().computeOnServer(s -> {
			PolishAnimal.setTiming(false);
			return new double[] {PolishAnimal.TICK_NANOS.sum() / 1e6, PolishAnimal.TICKS.sum()};
		});
		double perAnimal = t[1] == 0 ? Double.NaN : t[0] / t[1];
		long all = sp.getServer().computeOnServer(s -> (long) s.overworld().getEntities(ModEntities.wildBoar(), Entity::isAlive).size());
		long deer = sp.getServer().computeOnServer(s -> (long) s.overworld().getEntities(ModEntities.roeDeer(), Entity::isAlive).size());
		census.line("%s MSPT wild boar: 40 trial boars (%d loaded, %d roe deer), %.0f animal ticks in %d ticks: %.4f ms per animal and tick"
				+ " (budget %.2f)%s", label, all, deer, t[1], FaunaTrials.MSPT_TICKS, perAnimal, FaunaTrials.MSPT_BUDGET,
				REPORT_ONLY ? "; report only (-PtimingsReportOnly)" : "");
		if (!(perAnimal <= FaunaTrials.MSPT_BUDGET) && !REPORT_ONLY) {
			census.fail("%s MSPT %.4f ms per wild boar and tick above %.2f", label, perAnimal, FaunaTrials.MSPT_BUDGET);
		}
		sp.getServer().runOnServer(s -> boars.subList(0, 40).forEach(Entity::discard));
	}
}
