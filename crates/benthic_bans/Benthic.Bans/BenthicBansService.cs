using System;
using System.Runtime.InteropServices;
using System.Text;
using log4net;
using Nini.Config;
using OpenSim.Services.Interfaces;

namespace Benthic.Bans;


/// <summary>
/// OpenSim service adapter for IbansService.
/// This is only a tiny wrapper for the rust implementation of the service.
/// </summary>
public sealed class BenthicBansService : IBansService
{
    private static readonly ILog Log =
        LogManager.GetLogger(typeof(BenthicBansService));

    // Rust library inititalization entry point 
    [DllImport("benthic_bans", CallingConvention = CallingConvention.Cdecl)]
    private static extern int benthic_bans_init(byte[] path);

    // Rust ban lookup entry point 
    [DllImport("benthic_bans", CallingConvention = CallingConvention.Cdecl)]
    private static extern int benthic_is_banned(
        byte[] userId, byte[] ip, byte[] id0, byte[] origin);

    // Converts a C# string into a utf-8 byte array for passing to Rust 
    private static byte[] Utf8(string value) =>
        Encoding.UTF8.GetBytes(value + '\0');


    /// <summary>
    /// Initializes rust lib using the db path configured by the GateKeeperService section in the robust.ini 
    /// </summary>
    public BenthicBansService(IConfigSource config)
    {
        string path = config.Configs["GatekeeperService"]
            .GetString("BansDatabase", "");

        // fail initialization if the path is missing, or Rust fails to initialize
        if (string.IsNullOrWhiteSpace(path) ||
            benthic_bans_init(Utf8(path)) != 0)
            throw new Exception("Failed to initialize Benthic bans.");
        
        Log.Info("Benthic bans initialized.");
    }

    /// <summary>
    /// Checks if a hypergrid visitor is banned. 
    /// all checking is handled by Rust. 
    ///
    /// <param name="userID">Visitor's uuid</param>
    /// <param name="ip">Visitor's IP address</param>
    /// <param name="id0">Visitor's machine identity</param>
    /// <param name="origin">Visitor's home grid URL </param>
    /// <returns>True if banned or if the lookup fails; otherwise false.</returns>
    ///
    /// </summary> 
    public bool IsBanned(string userID, string ip, string id0, string origin)
    {
        try
        {
            // send the visitor info to Rst
            int result = benthic_is_banned(
                Utf8(userID), Utf8(ip), Utf8(id0), Utf8(origin));

            if (result < 0)
                Log.Error($"Benthic ban lookup failed: {result}");
            // return 0 for allowed, nonzero for banned or error
            return result != 0;
        }
        catch (Exception ex)
        {
            Log.Error("Benthic ban lookup failed.", ex);
            return true;
        }
    }
}
