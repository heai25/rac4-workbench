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
import java.util.ArrayList;
import java.util.List;

/**
 * Pass 4: split-address / .data handler, vtable and Moby-table recovery.
 *
 * Insomniac's EEGCC stores code pointers in .data/.rodata (handler tables such
 * as 0x21DFC8, switch/vtable arrays, Moby class descriptors pairing an oClass
 * id with Update/Draw/Spawn/Destroy callbacks). This pass walks initialized
 * data blocks in 4-byte steps and, for every word that is 4-byte aligned and
 * lands inside an executable range, creates a function at the target so the
 * hidden state-machine handlers and callbacks become analyzable.
 */
public class Rac4PalPointerRecoveryAnalyzer extends AbstractAnalyzer {

	public Rac4PalPointerRecoveryAnalyzer() {
		super("RAC4 PAL Pointer Recovery",
			"Recovers .data/.rodata handler, vtable and Moby-table code pointers "
				+ "into discovered functions.",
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

		// Executable [startOffset,endOffset] ranges to validate pointer targets.
		List<long[]> exec = new ArrayList<long[]>();
		for (MemoryBlock b : mem.getBlocks()) {
			if (b.isExecute()) {
				exec.add(new long[] { b.getStart().getOffset(), b.getEnd().getOffset() });
			}
		}
		if (exec.isEmpty()) {
			return true;
		}

		byte[] buf = new byte[4];
		int created = 0;
		for (MemoryBlock b : mem.getBlocks()) {
			if (b.isExecute() || !b.isInitialized()) {
				continue; // data blocks only
			}
			Address start = align4(b.getStart());
			Address end = b.getEnd();
			for (Address addr = start; addr.compareTo(end) <= 0; addr = addr.add(4)) {
				int len;
				try {
					len = mem.getBytes(addr, buf);
				} catch (Exception e) {
					continue;
				}
				if (len != 4) {
					continue;
				}
				int val = ((buf[0] & 0xFF) << 24) | ((buf[1] & 0xFF) << 16)
						| ((buf[2] & 0xFF) << 8) | (buf[3] & 0xFF);
				if (val <= 0 || (val & 3) != 0) {
					continue; // not a plausible aligned pointer
				}
				long off = val & 0xFFFFFFFFL;
				if (!inRanges(exec, off)) {
					continue;
				}
				Address target = program.getAddressFactory().getDefaultAddressSpace()
						.getAddress(off);
				if (target == null || fm.getFunctionAt(target) != null) {
					continue;
				}
				try {
					Function f = fm.createFunction(null, target, null,
							SourceType.ANALYSIS);
					if (f != null) {
						created++;
					}
				} catch (Exception e) {
					// invalid target; skip
				}
			}
		}
		Msg.info(getClass(), "RAC4 PAL Pointer Recovery: recovered " + created
				+ " .data code-pointer target(s) into functions");
		return true;
	}

	private boolean inRanges(List<long[]> ranges, long off) {
		for (long[] r : ranges) {
			if (off >= r[0] && off <= r[1]) {
				return true;
			}
		}
		return false;
	}

	private Address align4(Address a) {
		long off = a.getOffset() & 3;
		return off == 0 ? a : a.subtract(off);
	}
}