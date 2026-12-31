// VIPER-PATCH(one-panic-location): this file's `at`, `at_mut` and `clamped` were indexing
// and `clamp`, each with a panic location of its own.
use crate::one_site::At;
use crate::silk::define::NLSF_QUANT_MAX_AMPLITUDE;
use crate::silk::macros::silk_smulbb;
use crate::silk::structs::NLSFCodebook;

pub fn silk_nlsf_unpack(
    ec_ix: &mut [i16],
    pred_q8: &mut [u8],
    ps_nlsf_cb: &NLSFCodebook,
    cb1_index: usize,
) {
    let order = ps_nlsf_cb.order as usize;
    let ec_sel_ptr = ps_nlsf_cb.ec_sel.at(cb1_index * order / 2..);

    for i in (0..order).step_by(2) {
        let entry = *ec_sel_ptr.at(i / 2);
        *ec_ix.at_mut(i) =
            silk_smulbb(((entry >> 1) & 7) as i32, 2 * NLSF_QUANT_MAX_AMPLITUDE + 1) as i16;
        pred_q8[i] = *ps_nlsf_cb
            .pred_q8
            .at(i + ((entry & 1) as usize) * (order - 1));

        ec_ix[i + 1] =
            silk_smulbb(((entry >> 5) & 7) as i32, 2 * NLSF_QUANT_MAX_AMPLITUDE + 1) as i16;
        pred_q8[i + 1] = *ps_nlsf_cb
            .pred_q8
            .at(i + (((entry >> 4) & 1) as usize) * (order - 1) + 1);
    }
}
