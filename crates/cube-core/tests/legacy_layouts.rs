use cube_core::operations::execution::{self, Budget, Failure};
use serde_json::{Value, json};

fn byte_value(data: Vec<u8>) -> Value {
    json!({"base64":cube_core::encoding::base64_encode(&data)})
}

fn inspect(id: &str, data: Vec<u8>, options: Value) -> Result<Value, Failure> {
    execution::execute(
        id,
        1,
        &json!({"input":byte_value(data)}),
        &options,
        Budget::default(),
    )
}

#[test]
fn xex_preserves_vector_fragments_and_reports_overlapping_segments() {
    let input = vec![
        255, 255, 224, 2, 227, 2, 1, 8, 3, 8, 255, 255, 226, 2, 227, 2, 4, 8,
    ];
    let operation = "file.load_segments.inspect";
    let parsed = inspect(
        operation,
        input.clone(),
        json!({"profile":"atari_xex","retain_payload":true}),
    )
    .unwrap();
    assert_eq!(parsed["report"]["segments"][0]["start"], 0x2e0);
    assert_eq!(
        parsed["report"]["segments"][1]["overlaps"],
        json!([{"offset":0x2e2,"length":2}])
    );
    assert_eq!(parsed["report"]["vectors"][0]["kind"], "run");
    assert_eq!(parsed["report"]["vectors"][1]["kind"], "init");
    assert_eq!(parsed["payload"], byte_value(vec![1, 8, 3, 8, 4, 8]));
    assert!(
        inspect(
            operation,
            input,
            json!({"profile":"atari_xex","reject_overlaps":true})
        )
        .is_err()
    );
    assert!(
        inspect(
            operation,
            vec![0xff, 0xff, 0xaa, 0xbb],
            json!({"profile":"c64_prg"})
        )
        .is_err()
    );
}

#[test]
fn atr_seeks_after_exactly_three_short_boot_sectors() {
    let mut image = vec![0; 16 + 640];
    image[..8].copy_from_slice(&[0x96, 2, 40, 0, 0, 1, 0, 0]);
    image[15] = 1;
    image[16 + 384] = 0x58;
    let operation = "file.atr.inspect";
    let parsed = inspect(operation, image.clone(), json!({"sector":4})).unwrap();
    assert_eq!(parsed["report"]["sector_count"], 4);
    assert_eq!(parsed["report"]["selected"]["offset"], 400);
    assert_eq!(parsed["sector"], byte_value(image[400..].to_vec()));
    image.push(0);
    assert!(inspect(operation, image, json!({})).is_err());
}

#[test]
fn dos_mz_and_com_keep_raw_address_ranges() {
    let mut mz = vec![0; 36];
    mz[..2].copy_from_slice(b"MZ");
    for (offset, value) in [(2, 36_u16), (4, 1), (6, 1), (8, 2), (24, 28)] {
        mz[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    let op = "file.dos_layout.inspect";
    let result = inspect(op, mz.clone(), json!({"profile":"mz"})).unwrap();
    assert_eq!(
        result["report"]["load_image"],
        json!({"offset":32,"length":4})
    );
    assert_eq!(result["report"]["relocations"][0]["load_offset"], 0);
    mz[28] = 3;
    assert!(inspect(op, mz, json!({"profile":"mz"})).is_err());
    let result = inspect(op, vec![0; 65280], json!({"profile":"com"})).unwrap();
    assert_eq!(result["report"]["load_end_exclusive"], 65536);
}

#[test]
fn tos_prg_relocation_offsets_exclude_bss() {
    let mut prg = vec![0; 28 + 8 + 7];
    prg[..2].copy_from_slice(&[0x60, 0x1a]);
    prg[5] = 8;
    prg[13] = 16;
    prg[36..].copy_from_slice(&[0, 0, 0, 2, 2, 0, 0]);
    prg.pop();
    let operation = "file.tos_prg.inspect";
    let result = inspect(operation, prg.clone(), json!({})).unwrap();
    assert_eq!(result["report"]["relocations"], json!([2, 4]));
    prg[40] = 4;
    assert!(inspect(operation, prg, json!({})).is_err());
}

#[test]
fn raw_st_geometry_must_match_the_bpb() {
    let mut disk = vec![0; 512];
    disk[11..13].copy_from_slice(&512_u16.to_le_bytes());
    for index in [19, 24, 26] {
        disk[index] = 1;
    }
    let options =
        json!({"tracks":1,"sides":1,"sectors_per_track":1,"bytes_per_sector":512,"sector":0});
    let op = "file.atari_st.inspect";
    assert_eq!(
        inspect(op, disk.clone(), options.clone()).unwrap()["sector"],
        byte_value(disk.clone())
    );
    disk[26] = 2;
    assert!(inspect(op, disk, options).is_err());
}
