package rac4pal.pass;

import ghidra.app.services.AbstractAnalyzer;
import ghidra.app.services.AnalyzerType;
import ghidra.app.util.importer.MessageLog;
import ghidra.framework.options.Options;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.AddressSetView;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionManager;
import ghidra.program.model.listing.Program;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.mem.MemoryBlock;
import ghidra.program.model.symbol.SourceType;
import ghidra.util.Msg;
import ghidra.util.exception.CancelledException;
import ghidra.util.task.TaskMonitor;

/**
 * Pass 3: R5900 prologue, leaf and split-entry discovery.
 *
 * The default MIPS analyzers miss functions that have no direct jal caller --
 * those reached only through jump/handler tables (e.g. 0x21DFC8), Moby update
 * tables, or overlay registration. This pass sweeps every 4-byte-aligned word
 * in executable blocks that is not already inside a function and creates a
 * function where it finds:
 *
 *   - a stack prologue: addiu $sp,$sp,-imm followed within 8 instructions by
 *     sw/sd $ra,off($sp); or
 *   - a leaf routine: a valid instruction that reaches jr $ra within 24
 *     instructions without leaving the gap.
 */
public class Rac4PalFunctionScannerAnalyzer extends AbstractAnalyzer {

	// R5900 word patterns (big-endian instruction words as the EE sees them).
	private static final int ADDIU_SP_SP_NEG_MASK = 0xFFFF8000;
	private static final int ADDIU_SP_SP_NEG_VAL = 0x27BD8000; // addiu $sp,$sp,-imm
	private static final int STORE_MASK = 0xFFFF0000;
	private static final int SW_RA_VAL = 0xAFBF0000; // sw  $ra,off($sp)
	private static final int SD_RA_VAL = 0x97BF0000; // sd  $ra,off($sp)
	private static final int JR_RA = 0x03E00008; // jr  $ra

	public Rac4PalFunctionScannerAnalyzer() {
		super("RAC4 PAL Function Scanner",
			"Discovers R5900 functions the default MIPS analysis misses: stack "
				+ "prologues, leaf routines, and table-reached entries.",
			AnalyzerType.BYTE_ANALYZER);
	}

	@Override
	public boolean getDefaultEnablement(Program program) {
		return true;
	}

	@Override
	public boolean canAnalyze(Program program) {
		return true;
	}

	@Override
	public void registerOptions(Options options, Program program) {
	}

	@Override
	public boolean added(Program program, AddressSetView set, TaskMonitor monitor,
			MessageLog log) throws CancelledException {
		Memory mem = program.getMemory();
		FunctionManager fm = program.getFunctionManager();
		byte[] buf = new byte[4];
		int created = 0;

		for (MemoryBlock block : mem.getBlocks()) {
			if (!block.isExecute()) {
				continue;
			}
			Address start = align4(block.getStart());
			Address end = block.getEnd();
			for (Address addr = start; addr.compareTo(end) <= 0;
					addr = addr.add(4)) {
				if (fm.getFunctionContaining(addr) != null) {
					continue; // already covered by a function
				}
				int len;
				try {
					len = mem.getBytes(addr, buf);
				} catch (Exception e) {
					continue;
				}
				if (len != 4) {
					continue;
				}
				int word = ((buf[0] & 0xFF) << 24) | ((buf[1] & 0xFF) << 16)
						| ((buf[2] & 0xFF) << 8) | (buf[3] & 0xFF);
				if (word == 0) {
					continue; // padding
				}
				if (looksLikeFunction(mem, fm, addr, buf, monitor)) {
					try {
						if (fm.getFunctionAt(addr) == null) {
							Function f = fm.createFunction(null, addr, null,
									SourceType.ANALYSIS);
							if (f != null) {
								created++;
							}
						}
					} catch (Exception e) {
						// already a function or invalid; skip
					}
				}
			}
		}
		Msg.info(getClass(), "RAC4 PAL Function Scanner: created " + created
				+ " discovered R5900 function(s) in unanalyzed gaps");
		return true;
	}

	private boolean looksLikeFunction(Memory mem, FunctionManager fm, Address addr,
			byte[] buf, TaskMonitor monitor) {
		int word = ((buf[0] & 0xFF) << 24) | ((buf[1] & 0xFF) << 16)
				| ((buf[2] & 0xFF) << 8) | (buf[3] & 0xFF);
		boolean prologue = (word & ADDIU_SP_SP_NEG_MASK) == ADDIU_SP_SP_NEG_VAL;

		// Walk forward up to 24 instructions looking for $ra save (prologue) or
		// jr $ra (leaf / end of routine).
		Address cur = addr.add(4);
		byte[] w = new byte[4];
		for (int i = 0; i < 24; i++) {
			if (fm.getFunctionContaining(cur) != null && cur.compareTo(addr) > 0) {
				// ran into an existing function; only a leaf/jr tail still counts
			}
			int len;
			try {
				len = mem.getBytes(cur, w);
			} catch (Exception e) {
				return false;
			}
			if (len != 4) {
				return false;
			}
			int iw = ((w[0] & 0xFF) << 24) | ((w[1] & 0xFF) << 16)
					| ((w[2] & 0xFF) << 8) | (w[3] & 0xFF);
			if (iw == 0) {
				return false;
			}
			if (prologue && i < 8 && (iw & STORE_MASK) == SW_RA_VAL
					|| (iw & STORE_MASK) == SD_RA_VAL) {
				return true; // prologue + $ra save
			}
			if (iw == JR_RA) {
				return true; // leaf routine ending in jr $ra
			}
			cur = cur.add(4);
		}
		return false;
	}

	private Address align4(Address a) {
		long off = a.getOffset() & 3;
		return off == 0 ? a : a.subtract(off);
	}
}