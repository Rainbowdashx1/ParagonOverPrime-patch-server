const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const args = process.argv.slice(2);
if (args.length !== 3) {
  throw new Error('Usage: BuildOwnershipCandidate.js <input> <output> <manifest>');
}
const [input, output, manifestPath] = args;
if (path.resolve(input) === path.resolve(output)) throw new Error('input==output');

const expectedBaseHash = '8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154';
const expectedSize = 107014536;
const branchVa = 0x1414ec7a4n;
const expectedRaw = 0x14ebda4;
const expectedBranchBytes = Buffer.from([
  0x74, 0x0f, 0x32, 0xc0, 0x48, 0x8b, 0x5c, 0x24, 0x50,
  0x48, 0x83, 0xc4, 0x30, 0x5f, 0x5e, 0x5d, 0xc3,
  0x48, 0x8d, 0x54, 0x24, 0x20,
]);
const hash = data => crypto.createHash('sha256').update(data).digest('hex');
const fail = message => { throw new Error(message); };

const data = fs.readFileSync(input);
if (data.length !== expectedSize) fail(`base size ${data.length}`);
if (hash(data) !== expectedBaseHash) fail(`base hash ${hash(data)}`);
if (data.readUInt32LE(0) !== 0x00905a4d) fail('missing MZ');
const pe = data.readUInt32LE(0x3c);
if (data.readUInt32LE(pe) !== 0x00004550) fail('missing PE');
const sectionCount = data.readUInt16LE(pe + 6);
const optionalSize = data.readUInt16LE(pe + 20);
const optional = pe + 24;
if (data.readUInt16LE(optional) !== 0x20b) fail('not PE32+');
const imageBase = data.readBigUInt64LE(optional + 24);
const sectionTable = optional + optionalSize;
const sections = [];
for (let index = 0; index < sectionCount; index++) {
  const offset = sectionTable + index * 40;
  const name = data.subarray(offset, offset + 8).toString('ascii').replace(/\0.*$/, '');
  sections.push({
    name,
    virtualSize: data.readUInt32LE(offset + 8),
    virtualAddress: data.readUInt32LE(offset + 12),
    rawSize: data.readUInt32LE(offset + 16),
    rawAddress: data.readUInt32LE(offset + 20),
  });
}
const names = new Set(sections.map(section => section.name));
if (!names.has('.oprev') || !names.has('.oplog') || names.has('.oplist')) {
  fail(`section set ${[...names].join(',')}`);
}
for (let index = 0; index < 6; index++) {
  if (data[0x197f19b + index] !== 0x90) fail('collection-unlock NOP missing');
}
const rva = branchVa - imageBase;
if (rva !== 0x14ec7a4n) fail(`RVA ${rva.toString(16)}`);
const section = sections.find(candidate => {
  const start = BigInt(candidate.virtualAddress);
  const length = BigInt(Math.max(candidate.virtualSize, candidate.rawSize));
  return rva >= start && rva < start + length;
});
if (!section) fail('branch RVA has no section');
const raw = section.rawAddress + Number(rva - BigInt(section.virtualAddress));
if (raw !== expectedRaw) fail(`raw ${raw.toString(16)}`);
if (!data.subarray(raw, raw + expectedBranchBytes.length).equals(expectedBranchBytes)) {
  fail(`branch bytes ${data.subarray(raw, raw + expectedBranchBytes.length).toString('hex')}`);
}

const candidate = Buffer.from(data);
candidate[raw] = 0xeb;
let differences = 0;
for (let index = 0; index < data.length; index++) {
  if (data[index] !== candidate[index]) {
    if (index !== raw) fail(`unexpected difference ${index}`);
    differences++;
  }
}
if (differences !== 1 || candidate.length !== data.length) fail('diff is not one byte');
const candidateHash = hash(candidate);
fs.mkdirSync(path.dirname(output), { recursive: true });
fs.writeFileSync(output, candidate);
const written = fs.readFileSync(output);
if (!written.equals(candidate) || hash(written) !== candidateHash) fail('output verification failed');

const manifest = {
  label: 'Investigacion/artefacto candidato; no desplegado',
  input: path.resolve(input),
  base_sha256: expectedBaseHash,
  base_size: expectedSize,
  output: path.resolve(output),
  candidate_sha256: candidateHash,
  candidate_size: candidate.length,
  image_base: `0x${imageBase.toString(16)}`,
  section: section.name,
  branch_va: `0x${branchVa.toString(16)}`,
  branch_rva: `0x${rva.toString(16)}`,
  raw_offset: `0x${raw.toString(16)}`,
  before: '74 0F',
  after: 'EB 0F',
  before_instruction: 'JZ 0x1414ec7b5',
  after_instruction: 'JMP 0x1414ec7b5',
  changed_positions: 1,
  changed_ranges: 1,
  cave_required: false,
  oprev_extended: false,
  collection_unlock_nop_preserved: true,
  oprev_preserved: true,
  oplog_preserved: true,
  oplist_present: false,
  semantics: 'HasHero skips only its IsHeroDisabled early return; InventoryClientData membership and optional rotation still decide the result',
  scope: 'all HasHero callers; direct IsHeroDisabled/IsHeroActivated and ProductClientData remain unchanged',
  unknown_ids: 'no IDs are added; inventory or rotation membership remains required and server-side validation is unchanged',
};
fs.mkdirSync(path.dirname(manifestPath), { recursive: true });
fs.writeFileSync(manifestPath, JSON.stringify(manifest, null, 2) + '\n');
const diffPath = path.join(path.dirname(manifestPath), 'candidate-diff.tsv');
fs.writeFileSync(diffPath,
  'raw_offset\tva\tsection\tbefore\tafter\tbefore_instruction\tafter_instruction\n' +
  `0x${raw.toString(16)}\t0x${branchVa.toString(16)}\t${section.name}\t74\teb\tJZ 0x1414ec7b5\tJMP 0x1414ec7b5\n`);
console.log(JSON.stringify(manifest, null, 2));
