use cube_core::{
    encoding::base64_encode,
    operations::execution::{self, Budget, Failure},
};
use serde_json::{Value, json};

fn inspect(id: &str, data: &[u8], params: Value) -> Result<Value, Failure> {
    execution::execute(
        id,
        1,
        &json!({"input":bytes(data)}),
        &params,
        Budget::default(),
    )
}
fn bytes(data: &[u8]) -> Value {
    json!({"base64":base64_encode(data)})
}

#[test]
fn fat12_packed_entries_detect_cross_links_and_return_precise_file_size() {
    let mut disk = vec![0; 512 * 8];
    disk[11..13].copy_from_slice(&512_u16.to_le_bytes());
    for (offset, value) in [
        (13, 1),
        (14, 1),
        (16, 2),
        (17, 16),
        (19, 8),
        (21, 0xf8),
        (22, 1),
    ] {
        disk[offset] = value;
    }
    disk[510..512].copy_from_slice(&[0x55, 0xaa]);
    for offset in [512, 1024] {
        disk[offset..offset + 6].copy_from_slice(&[0xf8, 0xff, 0xff, 0xff, 0x0f, 0]);
    }
    let root = 1536;
    disk[root..root + 11].copy_from_slice(b"HELLO   TXT");
    disk[root + 26] = 2;
    disk[root + 28] = 3;
    disk[2048..2051].copy_from_slice(b"abc");
    let id = "file.fat.inspect";
    let params = json!({"partition_offset":0,"entry":0});
    let result = inspect(id, &disk, params.clone()).unwrap();
    assert_eq!(result["report"]["profile"], "fat12");
    assert_eq!(result["report"]["entries"][0]["name"], "HELLO.TXT");
    assert_eq!(result["file"], bytes(b"abc"));
    disk[1027] = 0xfe;
    assert!(inspect(id, &disk, params.clone()).is_err());
    disk[1027] = 0xff;
    disk.copy_within(root..root + 32, root + 32);
    disk[root + 32] = b'J';
    assert!(inspect(id, &disk, params).is_err());
}

#[test]
fn d64_bam_directory_selection_and_loop_with_exact_source_size() {
    let mut disk = vec![0; 174848 + 683];
    let bam = 357 * 256;
    disk[bam..bam + 3].copy_from_slice(&[18, 1, 0x41]);
    disk[bam + 0x90..bam + 0xa0].fill(0xa0);
    let dir = bam + 256;
    disk[dir + 1] = 0xff;
    disk[dir + 2..dir + 5].copy_from_slice(&[0x82, 1, 0]);
    disk[dir + 5..dir + 21].fill(0xa0);
    disk[dir + 5..dir + 7].copy_from_slice(b"HI");
    disk[dir + 30] = 1;
    disk[..4].copy_from_slice(&[0, 3, 1, 8]);
    disk[174848..].fill(1);
    let id = "file.d64.inspect";
    let options = json!({"entry":0});
    let result = inspect(id, &disk, options.clone()).unwrap();
    assert_eq!(result["report"]["entries"][0]["name_hex"], "4849");
    assert_eq!(result["report"]["errors"][682], 1);
    assert_eq!(result["file"], bytes(&[1, 8]));
    disk[0] = 1;
    assert!(inspect(id, &disk, options).is_err());
}

#[test]
fn apple_dos_catalog_and_file_sector_mapping_are_explicit() {
    let mut disk = vec![0; 143360];
    let vtoc = 17 * 16 * 256;
    for (index, value) in [
        (1, 17),
        (2, 15),
        (3, 3),
        (6, 254),
        (39, 122),
        (52, 35),
        (53, 16),
        (55, 1),
    ] {
        disk[vtoc + index] = value;
    }
    let catalog = vtoc + 15 * 256;
    disk[catalog + 11..catalog + 14].copy_from_slice(&[18, 1, 4]);
    disk[catalog + 14..catalog + 44].fill(0xa0);
    disk[catalog + 14] = 0xc1;
    disk[catalog + 44] = 2;
    let list = (18 * 16 + 1) * 256;
    disk[list + 12..list + 14].copy_from_slice(&[18, 2]);
    let file = (18 * 16 + 2) * 256;
    disk[file..file + 6].copy_from_slice(&[0, 32, 2, 0, 0x12, 0x34]);
    let id = "file.apple_dos.inspect";
    let result = inspect(id, &disk, json!({"entry":0})).unwrap();
    assert_eq!(result["report"]["entries"][0]["name_hex"], "c1");
    assert_eq!(result["file"], bytes(&disk[file..file + 256]));
    let mut reordered = vec![0; disk.len()];
    let dos_to_prodos = [0, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 15];
    for track in 0..35 {
        for (sector, &logical) in dos_to_prodos.iter().enumerate() {
            let old = (track * 16 + sector) * 256;
            let new = (track * 16 + logical) * 256;
            reordered[new..new + 256].copy_from_slice(&disk[old..old + 256]);
        }
    }
    let result = inspect(id, &reordered, json!({"sector_order":"prodos","entry":0})).unwrap();
    assert_eq!(result["file"], bytes(&disk[file..file + 256]));
    disk[list + 1..list + 3].copy_from_slice(&[18, 1]);
    assert!(inspect(id, &disk, json!({})).is_err());
}

#[test]
fn fat16_uses_bpb_cluster_count_and_exact_partition_offset() {
    let partition = 512;
    let total = 4106_u16;
    let mut image = vec![0; partition + usize::from(total) * 512];
    let boot = &mut image[partition..][..512];
    boot[11..13].copy_from_slice(&512_u16.to_le_bytes());
    boot[19..21].copy_from_slice(&total.to_le_bytes());
    for (offset, value) in [
        (13, 1),
        (14, 1),
        (16, 1),
        (17, 16),
        (21, 0xf8),
        (22, 17),
        (510, 0x55),
        (511, 0xaa),
    ] {
        boot[offset] = value;
    }
    let fat = partition + 512;
    image[fat..fat + 6].copy_from_slice(&[0xf8, 0xff, 0xff, 0xff, 0xff, 0xff]);
    let root = partition + 18 * 512;
    image[root..root + 11].copy_from_slice(b"FILE    BIN");
    image[root + 26] = 2;
    image[root + 28] = 3;
    let file = partition + 19 * 512;
    image[file..file + 3].copy_from_slice(&[0, 1, 255]);
    let operation = "file.fat.inspect";
    let budget = Budget {
        input_bytes: 3 << 20,
        ..Budget::default()
    };
    let input = json!({"input":bytes(&image)});
    let result = execution::execute(
        operation,
        1,
        &input,
        &json!({"partition_offset":partition,"entry":0}),
        budget,
    )
    .unwrap();
    assert_eq!(result["report"]["profile"], "fat16");
    assert_eq!(result["report"]["fat"]["offset"], fat);
    assert_eq!(result["report"]["root"]["offset"], root);
    assert_eq!(result["report"]["data_offset"], file);
    assert_eq!(result["file"], bytes(&[0, 1, 255]));
    assert!(
        execution::execute(operation, 1, &input, &json!({"partition_offset":0}), budget).is_err()
    );
}
