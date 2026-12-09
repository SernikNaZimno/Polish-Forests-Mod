package net.minecraft.util;

/** Compile stub of the golden tool (rust/golden/regen.sh): only what chunk/LooseCover needs, never called. */
public interface StringRepresentable {
	String getSerializedName();

	static <E extends Enum<E> & StringRepresentable> com.mojang.serialization.Codec<E> fromEnum(java.util.function.Supplier<E[]> values) {
		return null;
	}
}
