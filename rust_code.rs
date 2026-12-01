/////////////////////////
/// AI-ANNE / KI-ENNA ///
/////////////////////////

use std::time::{SystemTime, UNIX_EPOCH};

////////////////////
// (1) PRETRAINED //
////////////////////

mod pretrained {
    // ReLU
    fn relu(x: &[f64]) -> Vec<f64> {
        x.iter().map(|&v| v.max(0.0)).collect()
    }

    // Leaky ReLU
    fn leaky_relu(x: &[f64], alpha: f64) -> Vec<f64> {
        x.iter().map(|&v| if v >= 0.0 { v } else { alpha * v }).collect()
    }

    // Tanh
    fn tanh(x: &[f64]) -> Vec<f64> {
        x.iter().map(|&v| v.tanh()).collect()
    }

    // Sigmoid
    fn sigmoid(x: &[f64]) -> Vec<f64> {
        x.iter().map(|&v| 1.0 / (1.0 + (-v).exp())).collect()
    }

    // Single Neuron
    fn neuron(x: &[Vec<f64>], w: &[f64], b: f64, activation: &str) -> Vec<f64> {
        let mut tmp = zero_dim(&x[0]);
        for i in 0..x.len() {
            let weighted: Vec<f64> = x[i].iter().map(|&v| w[i] * v).collect();
            tmp = add_dim(&tmp, &weighted);
        }
        let z: Vec<f64> = tmp.iter().map(|&v| v + b).collect();
        match activation {
            "sigmoid" => sigmoid(&z),
            "relu" => relu(&z),
            "leaky_relu" => leaky_relu(&z, 0.01),
            "tanh" => tanh(&z),
            _ => panic!("Function unknown!"),
        }
    }

    // Mathematical Basics - I
    fn zero_dim(x: &[f64]) -> Vec<f64> { vec![0.0; x.len()] }

    // Mathematical Basics - II
    fn add_dim(x: &[f64], y: &[f64]) -> Vec<f64> {
        x.iter().zip(y).map(|(&a, &b)| a + b).collect()
    }

    // Mathematical Basics - III
    fn zeros(rows: usize, cols: usize) -> Vec<Vec<f64>> {
        vec![vec![0.0; cols]; rows]
    }

    // Mathematical Basics - IV
    fn transpose(m: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let mut mt = zeros(m[0].len(), m.len());
        for i in 0..m.len() {
            for j in 0..m[0].len() { mt[j][i] = m[i][j]; }
        }
        mt
    }

    // Mathematical Basics - V
    fn print_matrix(m: &[[usize; 2]; 2]) {
        for row in m { println!("{:?}", row); }
    }

    // Mathematical Basics - VI
    fn dense(nunit: usize, x: &[Vec<f64>], w: &[Vec<f64>], b: &[f64], activation: &str) -> Vec<Vec<f64>> {
        let mut res = Vec::new();
        for i in 0..nunit { res.push(neuron(x, &w[i], b[i], activation)); }
        res
    }

    pub fn run() {
        // Include Parameters from TensorFlow
        let w1 = vec![vec![-0.75323504, -0.25906014], vec![-0.46379513, -0.5019245], vec![2.1273055, 1.7724446], vec![1.1853403, 0.88468695]];
        let b1 = vec![0.53405946, 0.32578036];
        let w2 = vec![vec![-1.6785783, 2.0158117, 1.2769054], vec![-1.4055765, 0.6828738, 1.5902631]];
        let b2 = vec![1.18362, -1.1555661, -1.0966455];
        let w3 = vec![vec![0.729278, -1.0240695], vec![-0.80972326, 1.4383037], vec![-0.90892404, 1.6760625]];
        let b3 = vec![0.10695826, 0.01635581];
        let w4 = vec![vec![-0.2019448], vec![1.5772797]];
        let b4 = vec![-1.2177287];

        // Transpose
        let w1 = transpose(&w1);
        let w2 = transpose(&w2);
        let w3 = transpose(&w3);
        let w4 = transpose(&w4);

        // Standardized Dataset
        let (xtest, ytrue) = super::dataset();
        println!("{}", ytrue.len());

        // Neural Network Architecture
        let yout1 = dense(2, &transpose(&xtest), &w1, &b1, "relu");
        let yout2 = dense(3, &yout1, &w2, &b2, "sigmoid");
        let yout3 = dense(2, &yout2, &w3, &b3, "relu");
        let ypred = dense(1, &yout3, &w4, &b4, "sigmoid");
        println!("{:?}", ypred);

        // Confusion Matrix
        let ypred_class: Vec<u8> = ypred[0].iter().map(|&v| if v > 0.5 { 1 } else { 0 }).collect();
        println!("{:?}", ypred_class);
        classification_report(&ytrue, &ypred_class);
    }

    // Confusion Matrix Basics
    fn classification_report(ytrue: &[u8], ypred: &[u8]) {
        let (tn, fp, fn_, tp) = super::confusion_counts(ytrue, ypred);
        let accuracy = (tp + tn) as f64 / ytrue.len() as f64;
        println!("Accuracy: {}", accuracy);
        println!("Confusion Matrix:");
        print_matrix(&[[tn, fp], [fn_, tp]]);
    }
}

//////////////////////
// (2) SELFLEARNING //
//////////////////////

mod self_learning {
    // Sigmoid
    fn sigmoid(x: f64) -> f64 { 1.0 / (1.0 + (-x).exp()) }

    // Derivative of Sigmoid
    fn sigmoid_derivative(output: f64) -> f64 { output * (1.0 - output) }

    // ReLU
    fn relu(x: f64) -> f64 { x.max(0.0) }

    // Derivative of ReLU
    fn relu_derivative(output: f64) -> f64 { if output > 0.0 { 1.0 } else { 0.0 } }

    // Forward Propagation
    fn dense_forward(inputs: &[f64], weights: &[Vec<f64>], biases: &[f64], activation: &str) -> (Vec<f64>, Vec<f64>) {
        let mut outputs = Vec::new();
        let mut pre_activations = Vec::new();
        for (w, &b) in weights.iter().zip(biases) {
            let z = inputs.iter().zip(w).map(|(&i, &wij)| i * wij).sum::<f64>() + b;
            pre_activations.push(z);
            outputs.push(match activation {
                "sigmoid" => sigmoid(z),
                "relu" => relu(z),
                _ => panic!("Unknown activation"),
            });
        }
        (outputs, pre_activations)
    }

    // Backward Propagation
    fn dense_backward(inputs: &[f64], grad_outputs: &[f64], outputs: &[f64], pre_activations: &[f64], weights: &mut [Vec<f64>], biases: &mut [f64], activation: &str, lr: f64) -> Vec<f64> {
        let mut input_grads = vec![0.0; inputs.len()];
        for j in 0..weights.len() {
            let delta = grad_outputs[j] * match activation {
                "sigmoid" => sigmoid_derivative(outputs[j]),
                "relu" => relu_derivative(pre_activations[j]),
                _ => panic!("Unknown activation"),
            };
            for i in 0..inputs.len() {
                input_grads[i] += weights[j][i] * delta;
                weights[j][i] -= lr * delta * inputs[i];
            }
            biases[j] -= lr * delta;
        }
        input_grads
    }

    // Loss Function
    fn binary_cross_entropy(predicted: f64, target: f64) -> f64 {
        let epsilon = 1e-7;
        -(target * (predicted + epsilon).ln() + (1.0 - target) * (1.0 - predicted + epsilon).ln())
    }

    fn binary_cross_entropy_derivative(predicted: f64, target: f64) -> f64 {
        let epsilon = 1e-7;
        -(target / (predicted + epsilon)) + (1.0 - target) / (1.0 - predicted + epsilon)
    }

    // Function for Initializing Weights and Biases
    fn init_layer(input_size: usize, output_size: usize, rng: &mut super::Random) -> (Vec<Vec<f64>>, Vec<f64>) {
        let weights = (0..output_size).map(|_| (0..input_size).map(|_| rng.uniform()).collect()).collect();
        let biases = (0..output_size).map(|_| rng.uniform()).collect();
        (weights, biases)
    }

    pub fn run() {
        // Standardized Dataset
        let (xtest, ytrue) = super::dataset();

        // Initialize Weights and Biases
        let mut rng = super::Random::new();
        let (mut w1, mut b1) = init_layer(4, 3, &mut rng);
        let (mut w2, mut b2) = init_layer(3, 1, &mut rng);

        // Epochs and Learning Rate for Training
        let epochs = 100;
        let lr = 0.05;

        for epoch in 0..epochs {
            let mut total_loss = 0.0;
            for (xi, &yi) in xtest.iter().zip(&ytrue) {
                // Forward Pass
                let (out1, pre1) = dense_forward(xi, &w1, &b1, "relu");
                let (out2, pre2) = dense_forward(&out1, &w2, &b2, "sigmoid");
                let loss = binary_cross_entropy(out2[0], yi as f64);
                total_loss += loss;

                // Backward Pass
                let dl_dout2 = [binary_cross_entropy_derivative(out2[0], yi as f64)];
                let dl_dout1 = dense_backward(&out1, &dl_dout2, &out2, &pre2, &mut w2, &mut b2, "sigmoid", lr);
                let _ = dense_backward(xi, &dl_dout1, &out1, &pre1, &mut w1, &mut b1, "relu", lr);
            }
            if epoch % 10 == 0 || epoch == epochs - 1 {
                println!("Epoch {}, Loss: {:.4}", epoch + 1, total_loss);
            }
        }

        // Generate predictions
        let ypred: Vec<u8> = xtest.iter().map(|xi| predict(xi, &w1, &b1, &w2, &b2)).collect();
        // Show classification metrics
        classification_report(&ytrue, &ypred);
    }

    // Prediction
    fn predict(x: &[f64], w1: &[Vec<f64>], b1: &[f64], w2: &[Vec<f64>], b2: &[f64]) -> u8 {
        let (out1, _) = dense_forward(x, w1, b1, "relu");
        let (out2, _) = dense_forward(&out1, w2, b2, "sigmoid");
        if out2[0] > 0.5 { 1 } else { 0 }
    }

    // Confusion Matrix
    fn classification_report(ytrue: &[u8], ypred: &[u8]) {
        let (tn, fp, fn_, tp) = super::confusion_counts(ytrue, ypred);
        let accuracy = (tp + tn) as f64 / ytrue.len() as f64;
        println!("Accuracy: {:.3}", accuracy);
        println!("Confusion Matrix:");
        println!("TN: {}, FP: {}", tn, fp);
        println!("FN: {}, TP: {}", fn_, tp);
    }
}

// Shared Standardized Dataset (training and evaluation as in Python)
fn dataset() -> (Vec<Vec<f64>>, Vec<u8>) {
    let xtest = vec![
        vec![0.81575475, -0.21746808, -0.12904165, -0.65303909],
        vec![0.05761837, 1.59476592, 0.84485761, 1.71304456],
        vec![0.96738203, 0.68864892, -0.00730424, -0.41643072],
        vec![2.02877297, 0.38660992, 2.06223168, 1.00321947],
        vec![1.42226386, 0.99068792, 1.33180724, 0.29339437],
        vec![0.81575475, 0.99068792, 1.21006983, 1.4764362],
        vec![-1.00377258, 0.38660992, -0.49425387, -0.41643072],
        vec![0.05761837, -0.51950708, -0.00730424, 0.29339437],
        vec![0.36087292, 0.38660992, 1.08833242, 1.23982783],
        vec![0.66412748, 0.38660992, 0.35790798, 1.4764362],
        vec![0.05761837, 0.08457092, 0.84485761, 0.29339437],
        vec![-0.70051802, -0.51950708, 0.23617057, 0.53000274],
        vec![0.20924564, -0.21746808, 0.84485761, 1.00321947],
        vec![-0.24563619, 0.08457092, -0.25077906, -0.65303909],
        vec![-2.06516352, -1.42562408, -1.95510276, -1.59947255],
        vec![-1.15539985, -1.42562408, -1.34641572, -1.36286418],
        vec![0.05761837, -1.12358508, -0.00730424, -0.41643072],
        vec![0.20924564, 0.08457092, -0.73772869, -0.88964745],
        vec![-0.39726347, -0.51950708, 0.23617057, -0.17982236],
        vec![0.5125002, 0.08457092, -0.37251647, -0.88964745],
    ];
    let ytrue = vec![0, 1, 0, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
    (xtest, ytrue)
}

// Shared Confusion Matrix Basics
fn confusion_counts(ytrue: &[u8], ypred: &[u8]) -> (usize, usize, usize, usize) {
    assert_eq!(ytrue.len(), ypred.len());
    let (mut tn, mut fp, mut fn_, mut tp) = (0, 0, 0, 0);
    for (&actual, &predicted) in ytrue.iter().zip(ypred) {
        match (actual, predicted) {
            (0, 0) => tn += 1,
            (0, 1) => fp += 1,
            (1, 0) => fn_ += 1,
            (1, 1) => tp += 1,
            _ => panic!("Unknown class"),
        }
    }
    (tn, fp, fn_, tp)
}

// Pseudorandom Number Generator (xorshift64, no external crate)
struct Random { state: u64 }
impl Random {
    fn new() -> Self {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64).unwrap_or(1);
        Self { state: if seed == 0 { 1 } else { seed } }
    }

    // Uniform initialization in [-0.5, 0.5)
    fn uniform(&mut self) -> f64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 11) as f64) / 9007199254740992.0 - 0.5
    }
}

fn main() {
    println!("(1) VORTRAINIERT");
    pretrained::run();
    println!("\n(2) SELBSTLERNEND");
    self_learning::run();
}
