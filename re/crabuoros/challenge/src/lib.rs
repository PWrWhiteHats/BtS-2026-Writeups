use base64;
use pyo3::{prelude::*, types::PyString};

#[pyfunction]
pub fn op_14(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xb8c03f4")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xd186e1df86007dc3u64).wrapping_mul(0xa756e8b3c33911d3u64)
        ^ 0x693f844dde405317u64)
        .wrapping_add(0xba60c59b8b8afe1du64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x1098a85", tok ^ 0x8fabad5d5c1461aeu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_22(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xd850730")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xa799903c520e0df1u64).wrapping_mul(0xc377c81d6c080c0bu64)
        ^ 0x7076dc5ebd82b5c0u64)
        .wrapping_add(0x3655ad2ee705b73fu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x0e6c7a8", tok ^ 0xedecd68bf5083eceu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_6(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x0aeb98c")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xbe1a1a6b778ebb37u64).wrapping_mul(0x23e2a67b97b7bd1bu64)
        ^ 0x28ce8bd6b4cd11eau64)
        .wrapping_add(0x21ca1d900698e0eeu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xe126860", tok ^ 0x727094c39777b72bu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_20(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x3535678")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xbe608a0975bf5559u64).wrapping_mul(0xd6f1e17549d8c40fu64)
        ^ 0x1c4ff139e9afccd0u64)
        .wrapping_add(0x993c0561ab6ef944u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x79450ed", tok ^ 0xdb8a8901a9f62d1bu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_38(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x2d3e2a7")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x2d8253e9a3ed51bfu64).wrapping_mul(0xb10ff754a301fae7u64)
        ^ 0x7e958e058c88fb39u64)
        .wrapping_add(0x126e3cfd72777ffeu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x8524118", tok ^ 0xcf4a697a08eeb136u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_26(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xe126860")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x67c5a9f5f4130259u64).wrapping_mul(0xce7f4f3feb71866fu64)
        ^ 0x8ebfcdf30a110b13u64)
        .wrapping_add(0x7621f5e42e070381u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xdcf7bba", tok ^ 0x4b5b37333b9325cfu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_61(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xbbe2bdc")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x9644d243a96ecc50u64).wrapping_mul(0xd1b202f8b4916797u64)
        ^ 0x31cd21c66f638b3u64)
        .wrapping_add(0x9ca0c04b85911202u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x8593644", tok ^ 0x7305f9071ac77791u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_2(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x13b0fa5")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xc94e2f3c2ac4e096u64).wrapping_mul(0x8a375a91ccd1e1a7u64)
        ^ 0x6de8c3653b1f8c2eu64)
        .wrapping_add(0x6ee2cd74d6f0bfe0u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xda2435e", tok ^ 0xf997a49302a1d8b5u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_36(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xf9415ea")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xa2361ae77dcb2026u64).wrapping_mul(0x4e499a7b0a0bf445u64)
        ^ 0x4ababb5503ea8471u64)
        .wrapping_add(0x43c07c42016be58du64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x98a1026", tok ^ 0x40efa51e647e4ce5u64)?;
    Ok(())
}

#[pyfunction]
pub fn fin(py: Python<'_>) -> PyResult<bool> {
    use sha2::{Digest, Sha256};
    let main = PyModule::import(py, "__main__")?;
    let buf: Vec<u8> = main.getattr("flag")?.extract()?;
    let hash = format!("{:x}", Sha256::digest(&buf));
    Ok(hash == "6b2e7eba51acb322c3b628032003093bbc6d8cd3b1c3e2ccff803d373925bff0")
}

#[pyfunction]
pub fn op_25(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xff1863f")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xe1678509ec9f0353u64).wrapping_mul(0x35d87f30be8705b1u64)
        ^ 0x1b7f264b638ed0au64)
        .wrapping_add(0x40a0daad094ac94bu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xef9341c", tok ^ 0xd60dbc18b14de6b1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_54(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x4858613")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x3b2c3f04e4170bf2u64).wrapping_mul(0xb70ff3ef4a630441u64)
        ^ 0x3d87a491385f9ddu64)
        .wrapping_add(0xbac822fd53241b7u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x65e2336", tok ^ 0x8b70d5d6d9926bfu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_40(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xa3d54a4")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x7b636cfd17d2a2b7u64).wrapping_mul(0xf706459f3c4f9fffu64)
        ^ 0x8d267e75a6487d86u64)
        .wrapping_add(0xcbafdedde000030du64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xf0406e8", tok ^ 0xd2447c70fa6d06a8u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_1(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xf42984d")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x8ffb780a15629404u64).wrapping_mul(0x50ecce6e8284f301u64)
        ^ 0x7e569c1af9782a26u64)
        .wrapping_add(0xfc89f0e5da0c2afau64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x7ffe0a1", tok ^ 0xfa0b6c5096390ceu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_21(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x5bfc877")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x20d1eac9417fe2u64).wrapping_mul(0xceb66f7feb50ce73u64)
        ^ 0xd0f8cab16ec41a6eu64)
        .wrapping_add(0x86e3663f54584811u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xe7bad1e", tok ^ 0xdb2778c5825af1e1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_8(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xd336cfc")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x461cef0d36776901u64).wrapping_mul(0x53b11afd5bccebc9u64)
        ^ 0x4bbfb64858c82eb4u64)
        .wrapping_add(0x26e07c37a4c837c7u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x2394aba", tok ^ 0x9b755fbda5a19459u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_29(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x09a3246")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x3d20d23f9bac2e75u64).wrapping_mul(0x57a520546aba6391u64)
        ^ 0x7aff3a580d78f009u64)
        .wrapping_add(0xc88cbd6f1b07b7c1u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x0efb166", tok ^ 0xc297bddf7ab48496u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_31(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x822de8b")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xbc7cc820d267bef2u64).wrapping_mul(0x2f71161b478abd13u64)
        ^ 0xf0f7f032889ff66cu64)
        .wrapping_add(0x7dc353313d8477e2u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x517ba99", tok ^ 0xd8962877098e588du64)?;
    Ok(())
}

#[pyfunction]
pub fn op_46(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x57e8075")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x62b338cbd4166ccfu64).wrapping_mul(0x9c23b1e2908c4dbdu64)
        ^ 0x3c2a90367c74a1ecu64)
        .wrapping_add(0x4062ff76f9efbb96u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xae2e202", tok ^ 0x801b3393ab52ebfcu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_53(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x898f93b")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x512bda5d5495c63bu64).wrapping_mul(0x452d1560f717966bu64)
        ^ 0xe1a46bbdba666f6bu64)
        .wrapping_add(0x2176512a882d570fu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xce1859a", tok ^ 0xafc4a09c2363d8aeu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_42(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xae2e202")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x8bd6d39e9f60d43bu64).wrapping_mul(0x8a580ed1ca99d055u64)
        ^ 0x6114b3b19a5dc579u64)
        .wrapping_add(0xbdc4a185389c0e5u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x2d3e2a7", tok ^ 0xb7eb2ed2e36519eeu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_27(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x0118976")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xea52cd123e2f8e6cu64).wrapping_mul(0x43a76ed8929c4b87u64)
        ^ 0x1e4850c0558a1f3au64)
        .wrapping_add(0x6e1ffd72bed70fd2u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x0aeb98c", tok ^ 0x6922ed4a1fb631c5u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_9(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x836e506")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x6019560184af8c06u64).wrapping_mul(0x58b6411ba415da1du64)
        ^ 0x52ba4c675c7f77fbu64)
        .wrapping_add(0xcc83f495d484edbu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x18b868c", tok ^ 0x8c05c884aa302a81u64)?;
    Ok(())
}

#[pyfunction]
pub fn init(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let empty_list = pyo3::types::PyList::empty(py);
    main.setattr("flag", empty_list)?;
    main.setattr("_x3d856ee", 0xcafebabedeadc0deu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_56(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x65e2336")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x5b85949968945b1du64).wrapping_mul(0x5fbafc632102360bu64)
        ^ 0xa15639f87e08ff64u64)
        .wrapping_add(0x3e0bab245e93621u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x57e8075", tok ^ 0x4d93451428aeebfcu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_7(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xf0406e8")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xc3f72beffb508860u64).wrapping_mul(0x7f543661be67d385u64)
        ^ 0x4ada19311cf3317fu64)
        .wrapping_add(0x68ba6106b2788710u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x13b0fa5", tok ^ 0xd0e028b4fcefbff8u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_16(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x201cf03")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xdf446bc25fb2d17bu64).wrapping_mul(0xe3dbd3e7621fbb6fu64)
        ^ 0x165f5fd4c0523f7au64)
        .wrapping_add(0x13d7d30da0beb541u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x19f7577", tok ^ 0xdc3702d9bf9c2365u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_24(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xc40c509")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x19c8ba5f65d3f08cu64).wrapping_mul(0xb266d81b5f8c963bu64)
        ^ 0x221ef4b94d83bc50u64)
        .wrapping_add(0x484d75aa2818a7d9u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x5bfc877", tok ^ 0x7cb68002ce29eefbu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_59(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xc6bbe96")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x1114624cf2e2f161u64).wrapping_mul(0x678bd7b45dced6adu64)
        ^ 0x19a56e10613a7866u64)
        .wrapping_add(0x5fd006383bcd6e10u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x88fd839", tok ^ 0xf426b9e17543582cu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_34(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x8524118")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xee0937917e7df525u64).wrapping_mul(0xd5486e063290e757u64)
        ^ 0x114b2fe25f222e8au64)
        .wrapping_add(0xd985ec4882c90e8u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xa3d54a4", tok ^ 0xd0a9189eae2f476au64)?;
    Ok(())
}

#[pyfunction]
pub fn op_4(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x308ff2b")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xe232b1d3d738efdbu64).wrapping_mul(0x2a99d9aa08438e8fu64)
        ^ 0x3819df6dc438306eu64)
        .wrapping_add(0xd146c8a87a88b72bu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xb8c03f4", tok ^ 0xc2a05e703f821f55u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_50(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x4eaf4ff")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x206b4a51b2b3824eu64).wrapping_mul(0xbd25b4477edd7ab7u64)
        ^ 0x80c456439f9cc902u64)
        .wrapping_add(0x21ef9fcaf25b7983u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xaa30b7b", tok ^ 0x5ec429f06071b4e5u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_60(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x19f7577")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xb35cb16df0b06ffu64).wrapping_mul(0x7c1dc073889005f1u64)
        ^ 0xb64e344feb3ef640u64)
        .wrapping_add(0x3223c7e916ed73bcu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xf9415ea", tok ^ 0x4d0278ece4860e66u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_44(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x4b82fd3")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xc8035e6662be856du64).wrapping_mul(0xc5ddacb0441649bdu64)
        ^ 0x540e83a7bc52ab52u64)
        .wrapping_add(0x40f89443a6f92659u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xafe67b7", tok ^ 0x2aaa9f03cfa914c3u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_30(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xd920c60")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xb1beb99efaa07e08u64).wrapping_mul(0xd53833e38113fa9du64)
        ^ 0xb4888661c395ed3au64)
        .wrapping_add(0x9dea1203422bcd85u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x65f9fe2", tok ^ 0x15ae4b8a7d2381aau64)?;
    Ok(())
}

#[pyfunction]
pub fn op_28(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x0efb166")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x17c99c77229e2678u64).wrapping_mul(0x5991b13df4818b11u64)
        ^ 0x43b9bbb0069e32d1u64)
        .wrapping_add(0x1336937126a13213u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xc6bbe96", tok ^ 0xdd778378b56741d1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_23(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x0e6c7a8")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xc3fc7e9fb2f2ca99u64).wrapping_mul(0x5b4e56d8d9e1edcfu64)
        ^ 0x786ee3918294087du64)
        .wrapping_add(0xff77c96503975edeu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x898f93b", tok ^ 0xe7b8dae6157cef1au64)?;
    Ok(())
}

#[pyfunction]
pub fn op_19(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x1098a85")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x1b5b2b9787541d19u64).wrapping_mul(0x175ad205c45dadd9u64)
        ^ 0xaf813fdaaf1fe956u64)
        .wrapping_add(0xe8631e515b19499u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x0118976", tok ^ 0x91675fa45d370529u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_12(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x65f9fe2")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xb0209951a74aadeau64).wrapping_mul(0x872e575830d590b9u64)
        ^ 0xaa3c538f1c146dd4u64)
        .wrapping_add(0x376895e858fb3174u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xd0decbb", tok ^ 0xe02da29e490df3acu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_49(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xaa875e4")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x1870cfc08e24816bu64).wrapping_mul(0xf544af293e2dadabu64)
        ^ 0x4a400a9b356afd76u64)
        .wrapping_add(0xf33663e0a158f32cu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x8c08ab0", tok ^ 0x35d0fbc98737de27u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_57(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x94b63f5")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xe1df997a2044a61cu64).wrapping_mul(0x8b2e00a18a3ec0efu64)
        ^ 0x1aa9ce8d207158du64)
        .wrapping_add(0xde51b5dd74df0f7eu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x178b6b2", tok ^ 0x5e939fc99a4f191fu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_43(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xf272560")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xbb95c198f69cc428u64).wrapping_mul(0xb9655220d9d51f47u64)
        ^ 0xd38fc9d029749c4eu64)
        .wrapping_add(0x1021b1a4e70d15e3u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x5f89627", tok ^ 0x98cd6cc25c1e8530u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_37(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x88fd839")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xfc1cd88ba55e0437u64).wrapping_mul(0xcbe79bec3b9ad575u64)
        ^ 0xb3ea77bf132199ceu64)
        .wrapping_add(0xd72488900096bcd3u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x55df13b", tok ^ 0x75711e6370a34e12u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_52(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x69f97f2")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x6fa3ed84682d2b2fu64).wrapping_mul(0x1ab825260dbaba71u64)
        ^ 0x3dc465ca486fccc9u64)
        .wrapping_add(0xd0b99b0eb8035087u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xd850730", tok ^ 0x437e4bd205f6d34au64)?;
    Ok(())
}

#[pyfunction]
pub fn op_45(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xea128bd")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x454eb1e416fea5a7u64).wrapping_mul(0x4d82a0273fbed527u64)
        ^ 0x3ccfbde36693eb9du64)
        .wrapping_add(0x30df35ab2c988eedu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x826d6ed", tok ^ 0x816d589b62a479e1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_5(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xe774126")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xb7b566f4fb7765adu64).wrapping_mul(0x1a465cfb0ec6e061u64)
        ^ 0xeef45633619a032au64)
        .wrapping_add(0x2b05058baeee1558u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x6aa913d", tok ^ 0xe6cbe1b317d7a7b8u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_10(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xfded435")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x219c688cea9fbaf7u64).wrapping_mul(0xade6e844ae571967u64)
        ^ 0x267c0cb261ad78bu64)
        .wrapping_add(0x319feeb564269fdcu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x4845fc1", tok ^ 0x870b441eb81e510eu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_62(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xc5ac4bd")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xc220a329052c883bu64).wrapping_mul(0xd6ef26e1a77dfb67u64)
        ^ 0xbd3b68f97f684ceu64)
        .wrapping_add(0x74b9db932086e12u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x8076cdc", tok ^ 0x95f6db893b01ccecu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_11(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x39a871f")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x7a5a7751bfd2f664u64).wrapping_mul(0xa47875a9d2c82921u64)
        ^ 0x26aa46d17ca0d5c2u64)
        .wrapping_add(0x27a7b65b7201aba5u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x90613fe", tok ^ 0x83858afb5cbbb408u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_55(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xd0decbb")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xcf88468394f44971u64).wrapping_mul(0x4b0009261d6af489u64)
        ^ 0x1be99b0ad8c7fd25u64)
        .wrapping_add(0x52b3efcf0a01396au64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x3535678", tok ^ 0x82f54cb158fb3408u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_47(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x8754d43")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x622471c1cc00dcd5u64).wrapping_mul(0xe716e130ac5c561du64)
        ^ 0x9e846df6c3bf921au64)
        .wrapping_add(0x3e6b0666c589fec8u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x4439f7a", tok ^ 0xa6fa30e86b3ddd42u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_48(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x2394aba")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x40e92c9d4bce338cu64).wrapping_mul(0x426926c98b9c0563u64)
        ^ 0xbd380a4d005027d9u64)
        .wrapping_add(0xeb91bec347a870c3u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xfde2d3e", tok ^ 0xcca98c831ec3c5dcu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_35(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xce1859a")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x991e48099d647ffbu64).wrapping_mul(0xb625954852daf06bu64)
        ^ 0xdd7bfe6fc5ee714u64)
        .wrapping_add(0xb85e0452b517209du64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x39a871f", tok ^ 0x9c43163a5bca94eeu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_17(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xda2435e")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xda302de925b1ad86u64).wrapping_mul(0xd626f24beca4e853u64)
        ^ 0x5a811c5194bfeeabu64)
        .wrapping_add(0x56b8d3fe2d6f87afu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x8754d43", tok ^ 0xe75991b59d8be79au64)?;
    Ok(())
}

#[pyfunction]
pub fn op_41(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x04e8682")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xb1e3591a294f8cf0u64).wrapping_mul(0xecba4c7c68978e03u64)
        ^ 0xd6310c54da0f8ed4u64)
        .wrapping_add(0x9d1a01054eb37be6u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xf5e9a3b", tok ^ 0xa2f384098af0f83cu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_63(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x98a1026")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xe1bbaa1e95cd956du64).wrapping_mul(0xe435142f0f7cfe41u64)
        ^ 0xeba8f956b2b7843au64)
        .wrapping_add(0x7986e651074676dau64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xb186d5b", tok ^ 0xf745735f8d201e41u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_58(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xe7bad1e")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x3bb8f10f2a2dbec2u64).wrapping_mul(0x4019b5d81fc7ed7u64)
        ^ 0x33c8a843c303739au64)
        .wrapping_add(0xf24001ee2c9dd94cu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x4858613", tok ^ 0x8c7288092f6704cbu64)?;
    Ok(())
}

#[pyfunction]
pub fn op_15(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x90613fe")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xd45e4752d96e54d0u64).wrapping_mul(0x3281bd5c614e9003u64)
        ^ 0x9aaa64b9e94b4d81u64)
        .wrapping_add(0xc2c1a5e604c63436u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x228a118", tok ^ 0x3fc2125abbeb06d1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_3(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xdcf7bba")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x4fea95a17b574ebbu64).wrapping_mul(0x376a391179ae318fu64)
        ^ 0xcf46062518f901eu64)
        .wrapping_add(0x51c18087bead0d2cu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xd336cfc", tok ^ 0x69e823ff0f4ba6f4u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_51(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x79450ed")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x2ccabdda8c73d93au64).wrapping_mul(0x9b168e30aa9448c7u64)
        ^ 0xc89f50843d9951f7u64)
        .wrapping_add(0x1266ddd421f5986au64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x308ff2b", tok ^ 0x42c13ea2b1553780u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_33(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xb186d5b")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x509252f6e5e11840u64).wrapping_mul(0xa9b77320f2322c1bu64)
        ^ 0x7fa5abc2ef09b46bu64)
        .wrapping_add(0xf8b1f90179c4283u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xc40c509", tok ^ 0xac52ad1cfa95bd02u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_13(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x4439f7a")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xf21d74fdc4c81185u64).wrapping_mul(0xe80b42e385931045u64)
        ^ 0x4ca809c80d973b78u64)
        .wrapping_add(0xe8caeb7e5d9ead59u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x69f97f2", tok ^ 0x6d51b5bff08065e2u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_18(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x55df13b")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x63d024bf545ed5eau64).wrapping_mul(0x8f793226cf88b99bu64)
        ^ 0x5c32038c093ac49cu64)
        .wrapping_add(0xd7b6f50ad893a53eu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_xd920c60", tok ^ 0xc1a4e96b22886322u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_39(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_x3d856ee")?.extract()?;
    let byte_val: u64 = ((tok ^ 0xa51991a669b357dau64).wrapping_mul(0xf8c017dc4c8e1b6bu64)
        ^ 0xf69bb22f4c9eabf9u64)
        .wrapping_add(0x96a1d7e2386d75edu64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x09a3246", tok ^ 0xc7183661a8980fb1u64)?;
    Ok(())
}

#[pyfunction]
pub fn op_32(py: Python<'_>) -> PyResult<()> {
    let main = PyModule::import(py, "__main__")?;
    let tok: u64 = main.getattr("_xfde2d3e")?.extract()?;
    let byte_val: u64 = ((tok ^ 0x6425d94de75c53f8u64).wrapping_mul(0xb360384f84747ae1u64)
        ^ 0x8746c0b9f135e785u64)
        .wrapping_add(0x647e19a3443f4167u64)
        & 0xFF;
    let buf = main.getattr("flag")?;
    buf.call_method1("append", (byte_val,))?;
    main.setattr("_x201cf03", tok ^ 0x28b0293cc09987c1u64)?;
    Ok(())
}

#[pymodule]
mod crab {
    use pyo3::{prelude::*, types::PyDict};

    // #[pyfunction]
    // fn sum_as_string(a: usize, b: usize) -> PyResult<String> {
    //     Ok((a + b).to_string())
    // }
    // #[pyfunction]
    // fn sum_as_string_retarded(a: usize, b: usize) -> PyResult<String> {
    //     Python::attach(|py| {
    //         let s = PyModule::import(py, "challenge")?;
    //         let total: String = s.getattr("sum_as_string")?.call1((a, b))?.extract()?;
    //         Ok(total)
    //     })
    // }
    #[pyfunction]
    fn check_serial_code(serial_code: String) -> PyResult<bool> {
        let Ok(bytes) = base64::decode(&serial_code) else {
            return Ok(false);
        };
        let Ok(decoded) = String::from_utf8(bytes) else {
            return Ok(false);
        };
        Python::attach(|py| {
            let globals = PyDict::new(py);
            let drm_module = PyModule::new(py, "drm")?;
            drm_module.add_function(wrap_pyfunction!(super::op_53, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_20, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_30, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_52, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_9, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_23, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_48, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_54, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_7, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_35, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_63, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_16, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_12, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_61, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_45, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_59, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_34, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_28, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_50, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::fin, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_11, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_49, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_17, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_29, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_31, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_14, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_62, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_26, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_32, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_2, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_25, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_33, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_51, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_39, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_41, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_40, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_38, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_58, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_15, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_6, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_55, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_42, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_3, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_56, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_10, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_60, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_46, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_24, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_43, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_8, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::init, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_13, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_22, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_21, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_36, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_37, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_5, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_4, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_1, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_57, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_18, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_44, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_27, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_19, &drm_module)?)?;
            drm_module.add_function(wrap_pyfunction!(super::op_47, &drm_module)?)?;
            // Import and get sys.modules
            let sys = PyModule::import(py, "sys")?;
            let py_modules: Bound<'_, PyDict> = sys.getattr("modules")?.cast_into()?;

            // Insert foo into sys.modules
            py_modules.set_item("drm", drm_module)?;

            match Python::run(
                py,
                &std::ffi::CString::new(format!(
                    "import drm;drm.init();{};result = drm.fin()",
                    decoded
                ))?,
                Some(&globals),
                None,
            ) {
                Ok(_) => match globals.get_item("result") {
                    Ok(Some(v)) => v.extract().or(Ok(false)),
                    _ => Ok(false),
                },
                Err(_) => Ok(false),
            }
        })
    }
}
